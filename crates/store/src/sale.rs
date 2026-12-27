//! What only the front page of the store itself tells: the artwork it wears
//! during a sale. Steam has no other answer that names it.

use crate::{Result, StoreClient};

/// The front page's artwork during a sale: the picture behind the top of the
/// page and the pattern that repeats under all of it.
#[derive(Debug, Clone, PartialEq)]
pub struct SaleArt {
    pub banner: String,
    pub pattern: Option<String>,
}

impl SaleArt {
    fn from_page(html: &str) -> Option<Self> {
        // The address in the `url(…)` between `mark` and the next `end`.
        let url_after = |mark: &str, end: char| {
            let rest = &html[html.find(mark)? + mark.len()..];
            let rest = &rest[..rest.find(end)?];
            let url = rest[rest.find("url(")? + 4..].split(')').next()?.trim().trim_matches(['\'', '"']);
            from_steam(url).then(|| url.to_string())
        };
        Some(Self { banner: url_after("class=\"page_background_holder\"", '>')?, pattern: url_after("body.v7.seasonal_sale", '}') })
    }
}

/// Steam's own picture servers only.
fn from_steam(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|u| u.scheme() == "https" && u.host_str().is_some_and(|h| h.ends_with(".steamstatic.com")))
}

impl StoreClient {
    /// The artwork of a sale, `None` on an ordinary day. The page is large
    /// (1.4 MB): ask once, not for each visit.
    pub async fn sale_art(&self) -> Result<Option<SaleArt>> {
        let q = [("cc", &self.country), ("l", &self.language)];
        let html = self.http.get("https://store.steampowered.com/").query(&q).send().await?.error_for_status()?.text().await?;
        Ok(SaleArt::from_page(&html))
    }
}

#[cfg(test)]
mod tests {
    use super::SaleArt;

    #[test]
    fn sale_art_comes_from_the_front_page() {
        let page = |at: &str| {
            format!(
                "<style> body.v7.seasonal_sale {{ background: url('{at}/sale/tiled_bg_english.webp?t=1') repeat center top, #1f2a35; }} </style>\
                 <div class=\"page_background_holder\" style=\"max-height: 600px; background-image: url( '{at}/sale/page_bg_english.webp?t=1' )\" > </div>"
            )
        };
        let art = SaleArt::from_page(&page("https://shared.fastly.steamstatic.com")).unwrap();
        assert_eq!(art.banner, "https://shared.fastly.steamstatic.com/sale/page_bg_english.webp?t=1");
        assert_eq!(art.pattern.as_deref(), Some("https://shared.fastly.steamstatic.com/sale/tiled_bg_english.webp?t=1"));
        // Not from anywhere else.
        for other in ["http://shared.fastly.steamstatic.com", "https://steamstatic.com.example.org", "https://example.org#.steamstatic.com", "https://a.steamstatic.com@example.org", "file://a.steamstatic.com"] {
            assert_eq!(SaleArt::from_page(&page(other)), None, "{other}");
        }
    }

    #[test]
    fn an_ordinary_day_has_no_art() {
        assert_eq!(SaleArt::from_page("<div class=\"home_page_body_ctn\"></div>"), None);
        // A holder without a picture does not take the next one of the page.
        let next = "<div class=\"page_background_holder\"></div><div style=\"background: url('https://shared.fastly.steamstatic.com/a.jpg')\"></div>";
        assert_eq!(SaleArt::from_page(next), None);
        // A picture alone is enough.
        let alone = "<div class=\"page_background_holder\" style=\"background-image: url('https://shared.fastly.steamstatic.com/a.jpg')\"></div>";
        assert_eq!(SaleArt::from_page(alone).unwrap().pattern, None);
    }
}
