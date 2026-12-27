//! The results page of the store: every match of a search or of a maker, 50 at
//! a time, narrowed and sorted by Steam. It answers with the rows as HTML, of
//! which only the ids are read. The games come from `GetItems`.

use crate::{Result, StoreClient, html, query::QueryItem};
use model::AppId;

/// How many results Steam sends at a time.
pub const PAGE: u32 = 50;

/// The order of the results. The first is Steam's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Order {
    #[default]
    Relevance,
    Released,
    Name,
    PriceLow,
    PriceHigh,
    Reviews,
}

impl Order {
    pub const ALL: [Order; 6] = [Order::Relevance, Order::Released, Order::Name, Order::PriceLow, Order::PriceHigh, Order::Reviews];

    fn id(self) -> &'static str {
        match self {
            Order::Relevance => "",
            Order::Released => "Released_DESC",
            Order::Name => "Name_ASC",
            Order::PriceLow => "Price_ASC",
            Order::PriceHigh => "Price_DESC",
            Order::Reviews => "Reviews_DESC",
        }
    }
}

/// What to look for, and what the filters beside the results are set to.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Search {
    pub term: String,
    /// The games of one maker: "developer" or "publisher", and the name.
    pub maker: Option<(String, String)>,
    /// Hundredths. `Some(0)`: only free ones.
    pub max_price: Option<u32>,
    pub on_sale: bool,
    pub no_free: bool,
    pub tags: Vec<u32>,
    /// Windows, macOS, Linux: only games for one of those that are set.
    pub systems: [bool; 3],
    pub order: Order,
    /// Only what sells well among the new releases.
    pub popular_new: bool,
    /// Also the games that Steam leaves out while nobody is signed in: those
    /// for adults only, and those with much nudity.
    pub adult: bool,
}

impl Search {
    fn params(&self) -> Vec<(&str, String)> {
        let mut out = Vec::new();
        let mut set = |name, value: String| {
            if !value.is_empty() {
                out.push((name, value));
            }
        };
        set("term", self.term.clone());
        set("filter", if self.popular_new { "popularnew".into() } else { String::new() });
        set("maxprice", self.max_price.map(|max| if max == 0 { "free".into() } else { (max / 100).to_string() }).unwrap_or_default());
        set("specials", if self.on_sale { "1".into() } else { String::new() });
        set("hidef2p", if self.no_free { "1".into() } else { String::new() });
        set("tags", self.tags.iter().map(u32::to_string).collect::<Vec<_>>().join(","));
        set("os", ["win", "mac", "linux"].into_iter().zip(self.systems).filter(|(_, on)| *on).map(|(name, _)| name).collect::<Vec<_>>().join(","));
        set("sort_by", self.order.id().into());
        set("ignore_preferences", if self.adult { "1".into() } else { String::new() });
        out.extend(self.maker.as_ref().map(|(kind, name)| (kind.as_str(), name.clone())));
        out
    }
}

/// What Steam says about all results of a search together.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Facts {
    /// The most frequent tags and how many of the results have each.
    pub tags: Vec<(u32, u64)>,
    /// How many games Steam left out for what they contain.
    pub left_out: u64,
}

impl StoreClient {
    /// The ids on the results page for `params` from place `start`, and how many there are in all.
    pub(crate) async fn results_page(&self, params: &[(&str, String)], start: u32) -> Result<(Vec<AppId>, u64)> {
        let body = self.results_html(params, &[("json", "1"), ("infinite", "1")], start).await?;
        let answer: Answer = serde_json::from_str(&body)?;
        Ok((row_ids(&answer.results_html), answer.total_count))
    }

    async fn results_html(&self, params: &[(&str, String)], form: &[(&str, &str)], start: u32) -> Result<String> {
        let at = [("start", start.to_string()), ("count", PAGE.to_string()), ("cc", self.country.clone()), ("l", self.language.clone())];
        Ok(self.http.get("https://store.steampowered.com/search/results/").query(params).query(form).query(&at).send().await?.error_for_status()?.text().await?)
    }

    /// The results of `search` from place `start`, at most [`PAGE`], and how many there are in all.
    pub async fn results(&self, search: &Search, start: u32) -> Result<(Vec<QueryItem>, u64)> {
        let (ids, total) = self.results_page(&search.params(), start).await?;
        let mut known = self.items(&ids).await?;
        // Keep Steam's order.
        known.sort_by_key(|item| ids.iter().position(|id| *id == item.app_id));
        Ok((known, total))
    }

    /// The tags of all results of `search` and how many games were left out.
    /// They stand in the whole page only, not in the answer to [`Self::results`].
    pub async fn result_facts(&self, search: &Search) -> Result<Facts> {
        Ok(facts(&self.results_html(&search.params(), &[], 0).await?))
    }
}

#[derive(serde::Deserialize)]
struct Answer {
    #[serde(default)]
    results_html: String,
    #[serde(default)]
    total_count: u64,
}

/// The apps of the rows, each once. A bundle names several ("10,20"): the first is its main app.
pub(crate) fn row_ids(page: &str) -> Vec<AppId> {
    let mut ids = Vec::new();
    for part in page.split("data-ds-appid=\"").skip(1) {
        if let Ok(id) = part.split(['"', ',']).next().unwrap_or_default().parse::<AppId>()
            && !ids.contains(&id)
        {
            ids.push(id);
        }
    }
    ids
}

/// Read [`Facts`] off a results page. What is not found stays empty.
fn facts(page: &str) -> Facts {
    let tags = page.split_once("PopulateTagFacetData(").and_then(|(_, rest)| serde_json::Deserializer::from_str(rest).into_iter::<Vec<(u32, String)>>().next()?.ok());
    // "333 results match your search. 12 titles (including <a>…</a>) have been
    // excluded …": in every language the first number is the total. The names
    // of games in the links can have numbers too.
    let line = page.split_once("id=\"search_results_filtered_warning\"").and_then(|(_, rest)| rest.split_once("<div>")?.1.split_once("</div>")).map_or("", |line| line.0);
    let words: String = line.split("<a ").enumerate().map(|(i, part)| if i == 0 { part } else { part.split_once("</a>").map_or("", |p| p.1) }).collect();
    let left_out = numbers(&html::text(&words)).get(1).copied().unwrap_or(0);
    Facts { tags: tags.unwrap_or_default().into_iter().filter_map(|(tag, n)| Some((tag, n.parse().ok()?))).collect(), left_out }
}

/// The numbers in a sentence, "4,304" as one.
fn numbers(text: &str) -> Vec<u64> {
    text.split(|c: char| !c.is_ascii_digit() && !matches!(c, ',' | '.')).filter_map(|n| n.replace([',', '.'], "").parse().ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_filters_that_are_set_are_sent() {
        let search = Search { term: "hades".into(), ..Default::default() };
        assert_eq!(search.params(), [("term", "hades".to_owned())]);
        let search = Search { max_price: Some(1000), on_sale: true, tags: vec![19, 492], systems: [true, false, true], order: Order::PriceLow, ..search };
        let sent: Vec<String> = search.params().into_iter().map(|(k, v)| format!("{k}={v}")).collect();
        assert_eq!(sent, ["term=hades", "maxprice=10", "specials=1", "tags=19,492", "os=win,linux", "sort_by=Price_ASC"]);
        let search = Search { maker: Some(("publisher".into(), "Valve".into())), max_price: Some(0), ..Default::default() };
        assert_eq!(search.params(), [("maxprice", "free".to_owned()), ("publisher", "Valve".to_owned())]);
        let search = Search { popular_new: true, order: Order::Released, ..Default::default() };
        assert_eq!(search.params(), [("filter", "popularnew".to_owned()), ("sort_by", "Released_DESC".to_owned())]);
    }

    #[test]
    fn rows_name_each_app_once() {
        assert_eq!(row_ids(r#"<a data-ds-appid="10,20" ><a data-ds-appid="30"><a data-ds-appid="10"><a data-ds-bundleid="7">"#), [10, 30]);
        assert!(row_ids("").is_empty());
    }

    #[test]
    fn tags_and_games_left_out_are_read_off_the_page() {
        // Cut down from a real answer.
        let page = r#"<script>PopulateTagFacetData( [[4182,"206"],[492,"169"]], [], false );</script>
            <div id="search_results_filtered_warning" class="collapsed" >
            <div>4,333 résultats correspondent à votre recherche. 12 titres (dont <a href="https://store.steampowered.com/app/7">Game 2</a>) ont été exclus.</div>
            <div class="settings_tab"> </div></div>"#;
        assert_eq!(facts(page), Facts { tags: vec![(4182, 206), (492, 169)], left_out: 12 });
        let page = r#"PopulateTagFacetData( [], [], false ); <div id="search_results_filtered_warning"><div>7 results match your search.</div></div>"#;
        assert_eq!(facts(page), Facts::default());
        assert_eq!(facts("another page"), Facts::default());
    }
}
