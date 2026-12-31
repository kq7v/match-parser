mod cooldown;
mod integration;
mod messages;
mod worker;

pub use cooldown::Cooldown;
pub use integration::{Integration, NotifyError, Session};
pub use messages::Messages;
pub use worker::Worker;

pub struct Notification {
    pub title: String,
    pub url: Option<String>,
    pub signature: String,
    pub sections: Vec<Section>,
}

pub struct Section {
    pub title: String,
    pub lines: Vec<String>,
}

impl Notification {
    pub fn text(&self) -> String {
        let mut parts: Vec<String> = self.sections.iter().map(Section::text).collect();

        match &self.url {
            Some(url) => parts.push(format!("{}\n{url}", self.title)),
            None => parts.push(self.title.clone()),
        }
        parts.push(self.signature.clone());

        parts.join("\n\n")
    }
}

impl Section {
    fn text(&self) -> String {
        let mut text = self.title.clone();

        for line in &self.lines {
            text.push_str(&format!("\n - {line}"));
        }

        text
    }
}
