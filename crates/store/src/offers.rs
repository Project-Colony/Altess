//! The other ways to buy a game: its editions and the bundles it is in, what
//! they hold, and what a bundle costs when you own a part of it.

use crate::query::{QueryItem, RawDiscount, id_of, picture, sale_end};
use crate::{Price, Result, StoreClient};
use model::{AppId, Article};
use serde::Deserialize;
use std::collections::HashSet;

/// Steam's page of a game shows this many bundles and links to the rest.
const BUNDLES: usize = 3;

/// One thing in a bundle (a package) or in an edition (a game).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OfferPart {
    pub apps: Vec<AppId>,
    pub name: String,
    /// 231x87, empty if Steam has none.
    pub art: String,
    /// Its price alone, now and before a sale; `None` if Steam didn't give one.
    pub cents: Option<u64>,
    pub usual: Option<u64>,
}

impl OfferPart {
    pub fn is_owned(&self, owned: impl Fn(AppId) -> bool) -> bool {
        !self.apps.is_empty() && self.apps.iter().all(|app| owned(*app))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    pub article: Article,
    pub name: String,
    /// 460x215.
    pub art: String,
    pub platforms: (bool, bool, bool),
    /// There is a soundtrack in it.
    pub music: bool,
    pub parts: Vec<OfferPart>,
    /// What it costs, and before the discount of the bundle and of a sale.
    /// `None` when it isn't sold.
    pub price: Option<Price>,
    /// The discount that comes from the bundle alone.
    pub bundle_pct: u32,
    /// Sold only whole: someone who owns a part of it can give it away.
    pub as_set: bool,
    /// When a sale ends (unix seconds, 0 = no end date or no sale).
    pub ends: u64,
}

/// What Steam offers beside the game itself.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Offers {
    pub list: Vec<Offer>,
    /// How many bundles there are in all.
    pub bundles: usize,
}

/// What an offer means for someone who owns some of it.
#[derive(Debug, Clone, PartialEq)]
pub enum YourPrice {
    /// You own none of it: the price as it is.
    Full,
    OwnAll,
    /// "Complete your collection": only what is missing, for about this price.
    Complete { missing: usize, price: Price },
    /// You own some, but it is only sold whole.
    WholeSet,
    /// You own some, and only Steam's cart can say what the rest costs.
    InCart { missing: usize },
}

impl Offer {
    /// `owned` says whether you have a game.
    pub fn your_price(&self, owned: impl Fn(AppId) -> bool) -> YourPrice {
        let missing: Vec<&OfferPart> = self.parts.iter().filter(|p| !p.is_owned(&owned)).collect();
        if missing.len() == self.parts.len() {
            return YourPrice::Full;
        }
        if missing.is_empty() {
            return YourPrice::OwnAll;
        }
        if self.as_set || matches!(self.article, Article::Package(_)) {
            return YourPrice::WholeSet;
        }
        let count = missing.len();
        self.estimate(&missing).map_or(YourPrice::InCart { missing: count }, |price| YourPrice::Complete { missing: count, price })
    }

    /// The price of these parts alone. Steam takes the discount of the bundle
    /// off each part and rounds it to what the currency has: a cent, a yen,
    /// ten won. That unit is the one with which all parts together cost what
    /// Steam says the bundle costs. Without one there is no estimate.
    fn estimate(&self, parts: &[&OfferPart]) -> Option<Price> {
        let whole = self.price.as_ref()?;
        let pct = u64::from(self.bundle_pct.min(100));
        let after = |p: &OfferPart, unit: u64| p.cents.map(|c| c.saturating_sub((c * pct + 50 * unit) / (100 * unit) * unit));
        let all = |unit: u64| self.parts.iter().map(|p| after(p, unit)).sum::<Option<u64>>();
        let unit = [1, 100, 1_000, 10_000, 100_000].into_iter().find(|unit| whole.final_.is_some() && all(*unit) == whole.final_)?;
        let final_: u64 = parts.iter().map(|p| after(p, unit)).sum::<Option<u64>>()?;
        let usual: u64 = parts.iter().map(|p| p.usual.or(p.cents)).sum::<Option<u64>>()?;
        let sample = whole.formatted.as_deref()?;
        Some(Price {
            initial: Some(usual),
            final_: Some(final_),
            discount: ((usual.saturating_sub(final_) * 200 + usual) / (2 * usual.max(1))).min(99) as u8,
            currency: String::new(),
            formatted: Some(format_like(sample, final_)?),
            formatted_initial: Some(format_like(sample, usual)?),
        })
    }
}

/// `cents` written the way Steam wrote `sample` ("$116.84", "104,88€",
/// "5328 руб", "¥16,404"): same symbol, separators and decimals.
fn format_like(sample: &str, cents: u64) -> Option<String> {
    let start = sample.find(|c: char| c.is_ascii_digit())?;
    let end = sample.rfind(|c: char| c.is_ascii_digit())? + 1;
    let (prefix, number, suffix) = (&sample[..start], &sample[start..end], &sample[end..]);
    let seps: Vec<(usize, char)> = number.char_indices().filter(|(_, c)| !c.is_ascii_digit()).collect();
    let decimal = seps.last().filter(|(i, c)| number.len() - i - c.len_utf8() == 2).map(|(_, c)| *c);
    let group = seps.iter().map(|(_, c)| *c).find(|c| Some(*c) != decimal);
    let whole = if decimal.is_some() { cents / 100 } else { (cents + 50) / 100 };
    let digits = whole.to_string();
    let mut body = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            body.extend(group);
        }
        body.push(d);
    }
    if let Some(d) = decimal {
        body.push(d);
        body.push_str(&format!("{:02}", cents % 100));
    }
    Some(format!("{prefix}{body}{suffix}"))
}

impl StoreClient {
    /// The `editions` of a game and the bundles it is sold in, in Steam's order.
    pub async fn offers(&self, app: AppId, editions: &[u32]) -> Result<Offers> {
        let found: Vec<RawItem> = self.get_items(serde_json::json!([{ "appid": app }]), serde_json::json!({ "include_all_purchase_options": true })).await?;
        let mut bundles = found.first().map(bundles_of).unwrap_or_default();
        let count = bundles.len();
        bundles.truncate(BUNDLES);
        let articles: Vec<Article> = editions.iter().map(|id| Article::Package(*id)).chain(bundles).collect();
        if articles.is_empty() {
            return Ok(Offers::default());
        }
        let data = serde_json::json!({ "include_assets": true, "include_platforms": true, "include_included_items": true });
        let mut found: Vec<RawItem> = self.get_items(articles.iter().map(id_of).collect(), data).await?;
        let mut list: Vec<Offer> = articles
            .into_iter()
            .filter_map(|article| {
                let at = found.iter().position(|i| i.is(article) && !i.name.is_empty())?;
                Some(offer_of(article, found.swap_remove(at)))
            })
            .collect();
        // What an offer includes comes without pictures. The page still works if this fails.
        let apps: HashSet<AppId> = list.iter().flat_map(|o| &o.parts).filter_map(|p| p.apps.first().copied()).collect();
        if let Ok(found) = self.items(&Vec::from_iter(apps)).await {
            list.iter_mut().for_each(|o| apply_art(&mut o.parts, &found));
        }
        Ok(Offers { list, bundles: count })
    }
}

/// Each part gets the small picture of its first game.
fn apply_art(parts: &mut [OfferPart], found: &[QueryItem]) {
    for p in parts {
        let item = p.apps.first().and_then(|app| found.iter().find(|i| i.app_id == *app));
        if let Some(art) = item.and_then(|i| i.small.clone()) {
            p.art = art;
        }
    }
}

fn cents(s: &Option<String>) -> Option<u64> {
    s.as_deref().and_then(|v| v.parse().ok())
}

fn part_of(p: RawPart) -> OfferPart {
    let o = p.best_purchase_option.unwrap_or_default();
    let cents_now = cents(&o.final_price_in_cents);
    OfferPart {
        apps: if p.included_appids.is_empty() { Vec::from_iter(p.appid) } else { p.included_appids },
        name: p.name,
        art: String::new(),
        cents: cents_now,
        usual: cents(&o.original_price_in_cents).or(cents_now),
    }
}

/// Steam also lists a bundle's packages for other regions, with no name or
/// price here. They aren't separate items: the same games are in a package
/// that has a price.
fn sold_parts(parts: Vec<OfferPart>) -> Vec<OfferPart> {
    let priced: HashSet<AppId> = parts.iter().filter(|p| p.cents.is_some()).flat_map(|p| p.apps.iter().copied()).collect();
    parts.into_iter().filter(|p| p.cents.is_some() || (!p.name.is_empty() && !p.apps.iter().all(|a| priced.contains(a)))).collect()
}

fn offer_of(article: Article, i: RawItem) -> Offer {
    let art = i.assets.as_ref().and_then(|a| Some(picture(a.asset_url_format.as_deref()?, a.header.as_deref()?)));
    let RawIncluded { included_apps, included_packages } = i.included_items;
    let parts = if matches!(article, Article::Bundle(_)) && !included_packages.is_empty() { sold_parts(included_packages.into_iter().map(part_of).collect()) } else { included_apps.into_iter().map(part_of).collect() };
    let o = i.best_purchase_option.unwrap_or_default();
    let discount = if o.combined_discount_pct > 0 { o.combined_discount_pct } else { o.discount_pct.max(o.bundle_discount_pct) };
    Offer {
        article,
        name: i.name,
        art: art.unwrap_or_else(|| model::art::header(i.included_appids.first().copied().unwrap_or(0))),
        platforms: (i.platforms.windows, i.platforms.mac, i.platforms.steamos_linux),
        // Steam's number for soundtracks.
        music: i.included_types.contains(&11),
        parts,
        price: cents(&o.final_price_in_cents).map(|now| Price {
            initial: cents(&o.price_before_bundle_discount).or(cents(&o.original_price_in_cents)).or(Some(now)),
            final_: Some(now),
            discount: discount.min(100) as u8,
            currency: String::new(),
            formatted: o.formatted_final_price,
            formatted_initial: o.formatted_price_before_bundle_discount.or(o.formatted_original_price),
        }),
        bundle_pct: o.bundle_discount_pct,
        as_set: o.must_purchase_as_set,
        ends: sale_end(&o.active_discounts),
    }
}

fn bundles_of(i: &RawItem) -> Vec<Article> {
    i.purchase_options.iter().filter_map(|o| o.bundleid.filter(|id| *id != 0)).map(Article::Bundle).collect()
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawItem {
    item_type: u32,
    id: u32,
    name: String,
    assets: Option<RawAssets>,
    platforms: RawPlatforms,
    best_purchase_option: Option<RawOption>,
    purchase_options: Vec<RawOption>,
    included_items: RawIncluded,
    included_types: Vec<u32>,
    included_appids: Vec<AppId>,
}

impl RawItem {
    fn is(&self, article: Article) -> bool {
        crate::query::article(self.item_type, self.id) == article
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawAssets {
    asset_url_format: Option<String>,
    header: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawPlatforms {
    windows: bool,
    mac: bool,
    steamos_linux: bool,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawIncluded {
    included_apps: Vec<RawPart>,
    included_packages: Vec<RawPart>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawPart {
    appid: Option<AppId>,
    name: String,
    included_appids: Vec<AppId>,
    best_purchase_option: Option<RawOption>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawOption {
    bundleid: Option<u32>,
    final_price_in_cents: Option<String>,
    original_price_in_cents: Option<String>,
    formatted_final_price: Option<String>,
    formatted_original_price: Option<String>,
    price_before_bundle_discount: Option<String>,
    formatted_price_before_bundle_discount: Option<String>,
    bundle_discount_pct: u32,
    discount_pct: u32,
    combined_discount_pct: u32,
    must_purchase_as_set: bool,
    active_discounts: Vec<RawDiscount>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(app: AppId, usual: u64, cents: u64) -> OfferPart {
        OfferPart { apps: vec![app], cents: Some(cents), usual: Some(usual), ..Default::default() }
    }

    fn bundle(parts: Vec<OfferPart>, pct: u32, cents: u64, text: &str) -> Offer {
        let price = Price { final_: Some(cents), formatted: Some(text.into()), ..Default::default() };
        Offer { article: Article::Bundle(1), name: "B".into(), art: String::new(), platforms: Default::default(), music: false, parts, price: Some(price), bundle_pct: pct, as_set: false, ends: 0 }
    }

    fn rest(your: YourPrice) -> (usize, String, String, u8) {
        let YourPrice::Complete { missing, price } = your else { panic!("{your:?}") };
        (missing, price.label(), price.original_label().unwrap_or_default(), price.discount)
    }

    #[test]
    fn a_collection_is_completed_for_what_steam_asks() {
        // A bundle of four in a sale. Steam's own page asks 23,10€ of someone who has the first one,
        // instead of 48,49€: 1565 + 219 + 526, the discounts rounded to the nearest cent.
        let four = || vec![part(10, 2450, 612), part(20, 2899, 1739), part(30, 975, 243), part(40, 975, 585)];
        let b = bundle(four(), 10, 2861, "28,61€");
        assert_eq!(rest(b.your_price(|a| a == 10)), (3, "23,10€".into(), "48,49€".into(), 52));
        // Without a sale only the discount of the bundle is left.
        let b = bundle(vec![part(10, 999, 999), part(20, 1999, 1999)], 10, 2698, "$26.98");
        assert_eq!(rest(b.your_price(|a| a == 10)), (1, "$17.99".into(), "$19.99".into(), 10));
    }

    #[test]
    fn discounts_are_rounded_to_what_the_currency_has() {
        // Whole yen, then tens of won.
        let yen = bundle(vec![part(10, 99_900, 99_900), part(20, 45_500, 45_500)], 10, 130_800, "¥1,308");
        assert_eq!(rest(yen.your_price(|a| a == 10)).1, "¥409");
        let won = bundle(vec![part(10, 1_125_000, 1_125_000), part(20, 2_153_000, 2_153_000)], 15, 2_786_000, "₩ 27,860");
        assert_eq!(rest(won.your_price(|a| a == 10)).1, "₩ 18,300");
    }

    #[test]
    fn owning_none_or_all() {
        let b = bundle(vec![part(10, 999, 999), part(20, 1999, 1999)], 10, 2698, "$26.98");
        assert_eq!(b.your_price(|_| false), YourPrice::Full);
        assert_eq!(b.your_price(|_| true), YourPrice::OwnAll);
        // A part without a game is never owned.
        assert!(!OfferPart::default().is_owned(|_| true));
    }

    #[test]
    fn what_is_sold_whole_has_no_price_for_a_part() {
        let mut b = bundle(vec![part(10, 999, 999), part(20, 1999, 1999)], 10, 2698, "$26.98");
        b.article = Article::Package(1);
        assert_eq!(b.your_price(|a| a == 10), YourPrice::WholeSet);
        b.article = Article::Bundle(1);
        b.as_set = true;
        assert_eq!(b.your_price(|a| a == 10), YourPrice::WholeSet);
    }

    #[test]
    fn no_made_up_price_when_the_parts_dont_add_up() {
        let b = bundle(vec![part(10, 999, 999), part(20, 1999, 1999)], 10, 2500, "$25.00");
        assert_eq!(b.your_price(|a| a == 10), YourPrice::InCart { missing: 1 });
        let mut b = bundle(vec![part(10, 999, 999), part(20, 1999, 1999)], 10, 2698, "$26.98");
        b.parts[1].cents = None;
        assert_eq!(b.your_price(|a| a == 10), YourPrice::InCart { missing: 1 });
        b.price = None;
        assert_eq!(b.your_price(|a| a == 10), YourPrice::InCart { missing: 1 });
    }

    #[test]
    fn prices_are_written_the_way_steam_wrote_them() {
        assert_eq!(format_like("$116.84", 1348).as_deref(), Some("$13.48"));
        assert_eq!(format_like("104,88€", 123456).as_deref(), Some("1234,56€"));
        assert_eq!(format_like("R$403,04", 5).as_deref(), Some("R$0,05"));
        assert_eq!(format_like("5328 руб", 120000).as_deref(), Some("1200 руб"));
        assert_eq!(format_like("¥16,404", 1234500).as_deref(), Some("¥12,345"));
        assert_eq!(format_like("$1,299.00", 123456).as_deref(), Some("$1,234.56"));
        assert_eq!(format_like("Free", 100), None);
    }

    #[test]
    fn reads_a_bundle_as_steam_sends_it() {
        let json = r#"{"item_type":2,"id":232,"name":"Valve Complete Pack","included_appids":[240,620],"included_types":[0,11],"platforms":{"windows":true,"steamos_linux":true,"vr_support":{}},
            "assets":{"asset_url_format":"steam/bundles/232/x/${FILENAME}?t=1","header":"header.jpg"},
            "best_purchase_option":{"bundleid":232,"final_price_in_cents":"1348","original_price_in_cents":"1498","formatted_final_price":"$13.48","bundle_discount_pct":10,
              "price_before_bundle_discount":"1498","formatted_price_before_bundle_discount":"$14.98","must_purchase_as_set":false,"combined_discount_pct":10},
            "included_items":{"included_apps":[{"appid":240,"id":240,"name":"CS"}],"included_packages":[
              {"id":37,"appid":240,"name":"Counter-Strike: Source","included_appids":[240],"best_purchase_option":{"packageid":37,"final_price_in_cents":"999","formatted_final_price":"$9.99"}},
              {"id":7877,"appid":620,"name":"Portal 2","included_appids":[620],"best_purchase_option":{"packageid":7877,"final_price_in_cents":"499","original_price_in_cents":"999","formatted_final_price":"$4.99"}}]}}"#;
        let raw: RawItem = serde_json::from_str(json).unwrap();
        assert!(raw.is(Article::Bundle(232)) && !raw.is(Article::Package(232)));
        let o = offer_of(Article::Bundle(232), raw);
        let price = o.price.unwrap();
        assert_eq!((o.name.as_str(), o.bundle_pct, o.as_set, o.platforms), ("Valve Complete Pack", 10, false, (true, false, true)));
        assert_eq!((price.final_, price.discount, price.label().as_str(), price.original_label().as_deref()), (Some(1348), 10, "$13.48", Some("$14.98")));
        assert!(o.music && o.art.ends_with("steam/bundles/232/x/header.jpg?t=1"));
        assert_eq!(o.parts.len(), 2);
        assert_eq!((o.parts[1].name.as_str(), o.parts[1].apps.as_slice(), o.parts[1].cents, o.parts[1].usual), ("Portal 2", &[620][..], Some(499), Some(999)));
        assert_eq!(o.parts[0].usual, Some(999));
    }

    #[test]
    fn an_edition_lists_its_games() {
        let json = r#"{"item_type":1,"id":7877,"name":"Portal 2","included_appids":[620],"best_purchase_option":{"packageid":7877,"final_price_in_cents":"999","formatted_final_price":"$9.99","active_discounts":[{"discount_end_date":1799085600},{}]},
            "included_items":{"included_apps":[{"appid":620,"id":620,"name":"Portal 2"}]}}"#;
        let o = offer_of(Article::Package(7877), serde_json::from_str(json).unwrap());
        assert_eq!((o.parts.len(), o.parts[0].apps[0], o.art.as_str(), o.ends), (1, 620, model::art::header(620).as_str(), 1799085600));
        assert_eq!(o.your_price(|_| true), YourPrice::OwnAll);
        // Not sold here.
        assert_eq!(offer_of(Article::Package(1), RawItem::default()).price, None);
    }

    #[test]
    fn other_regions_packages_arent_extra_items() {
        let unsold = OfferPart { apps: vec![10], name: "Same game, other region".into(), ..Default::default() };
        let nameless = OfferPart::default();
        let only_here = OfferPart { apps: vec![30], name: "No priced package has this".into(), ..Default::default() };
        let kept = sold_parts(vec![part(10, 999, 999), unsold, nameless, only_here]);
        assert_eq!(kept.iter().map(|p| p.apps[0]).collect::<Vec<_>>(), [10, 30]);
    }

    #[test]
    fn parts_get_their_games_small_pictures() {
        let mut parts = vec![part(10, 999, 999), part(20, 499, 499)];
        let small = |id, small: Option<&str>| QueryItem { app_id: id, small: small.map(String::from), ..Default::default() };
        apply_art(&mut parts, &[small(20, None), small(10, Some("ten.jpg"))]);
        assert_eq!((parts[0].art.as_str(), parts[1].art.as_str()), ("ten.jpg", ""));
    }

    #[test]
    fn a_game_names_the_bundles_it_is_in() {
        let json = r#"{"id":620,"name":"Portal 2","purchase_options":[
            {"packageid":7877,"purchase_option_name":"Portal 2","formatted_final_price":"$9.99"},
            {"bundleid":234,"purchase_option_name":"Portal Bundle","formatted_final_price":"$14.98","bundle_discount_pct":25}]}"#;
        assert_eq!(bundles_of(&serde_json::from_str(json).unwrap()), [Article::Bundle(234)]);
    }
}
