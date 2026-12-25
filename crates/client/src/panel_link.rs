//! What the page and the moderation panel say to each other. Plain Rust,
//! tested on the host.

use lambdaria_shared::Lang;
use serde::{Deserialize, Serialize};

/// How something went in the panel, for a notice of the page: the finished
/// text, as the page does not have the panel's texts. It comes in both
/// languages, because the player may change theirs while it is on screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelNotice {
    /// Whether it went as asked. It only picks the icon.
    pub done: bool,
    pub pt: String,
    pub en: String,
}

impl PanelNotice {
    pub fn text(&self, lang: Lang) -> &str {
        match lang {
            Lang::Pt => &self.pt,
            Lang::En => &self.en,
        }
    }
}
