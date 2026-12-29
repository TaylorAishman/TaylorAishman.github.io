//! One post: a Markdown file with a short header.

use pulldown_cmark::{Options, Parser, html};

#[derive(Clone, Copy, PartialEq)]
pub enum Section {
    Updates,
    Writing,
}

impl Section {
    pub const ALL: [Self; 2] = [Self::Updates, Self::Writing];

    pub fn name(self) -> &'static str {
        match self {
            Self::Updates => "updates",
            Self::Writing => "writing",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Updates => "Updates",
            Self::Writing => "Writing",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::Updates => "Progress and releases for each project.",
            Self::Writing => "Articles and technical notes.",
        }
    }
}

#[derive(Debug, Default)]
pub struct Post {
    pub slug: String,
    pub date: String,
    pub title: String,
    pub summary: String,
    pub project: Option<String>,
    pub version: Option<String>,
    /// The day of writing, for a post about an earlier date.
    pub written: Option<String>,
    pub draft: bool,
    pub html: String,
}

impl Post {
    /// `stem` is the file name without `.md`: a date, then the name used in the address.
    pub fn parse(stem: &str, text: &str) -> Result<Self, String> {
        let (date, slug) = split_name(stem).ok_or("name the file YYYY-MM-DD-short-name.md")?;
        let mut post = Self { slug: slug.into(), date: date.into(), ..Self::default() };

        let text = text.replace("\r\n", "\n");
        let (header, body) = text
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .ok_or("start the file with a header between two lines of ---")?;
        for line in header.lines().filter(|l| !l.trim().is_empty()) {
            let (key, value) = line.split_once(':').ok_or(format!("no colon in: {line}"))?;
            let value = value.trim();
            if value.is_empty() {
                return Err(format!("{key} has no value"));
            }
            match key.trim() {
                "title" => post.title = value.into(),
                "summary" => post.summary = value.into(),
                "project" => post.project = Some(value.into()),
                "version" => post.version = Some(value.into()),
                "written" => post.written = Some(value.into()),
                "draft" => post.draft = value.parse().map_err(|_| "draft must be true or false")?,
                key => return Err(format!("unknown header key: {key}")),
            }
        }
        if post.title.is_empty() || post.summary.is_empty() {
            return Err("the header needs a title and a summary".into());
        }
        if post.version.is_some() && post.project.is_none() {
            return Err("a version needs a project".into());
        }
        if let Some(written) = &post.written
            && (!is_date(written) || *written <= post.date)
        {
            return Err("written must be a date after the date of the post".into());
        }
        let options =
            Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_FOOTNOTES;
        html::push_html(&mut post.html, Parser::new_ext(body, options));
        Ok(post)
    }

    pub fn section(&self) -> Section {
        if self.project.is_some() { Section::Updates } else { Section::Writing }
    }

    /// The day on which the text last became new to a reader.
    pub fn updated(&self) -> &str {
        self.written.as_deref().unwrap_or(&self.date)
    }

    pub fn path(&self) -> String {
        format!("/{}/{}/", self.section().name(), self.slug)
    }
}

fn split_name(stem: &str) -> Option<(&str, &str)> {
    let (date, slug) = stem.split_at_checked(10)?;
    let slug = slug.strip_prefix('-')?;
    let good = is_date(date)
        && !slug.is_empty()
        && slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    good.then_some((date, slug))
}

fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts[..] else { return false };
    let number = |text: &str, length: usize| -> Option<u32> {
        let digits = text.len() == length && text.bytes().all(|b| b.is_ascii_digit());
        digits.then(|| text.parse().ok())?
    };
    number(year, 4).is_some()
        && number(month, 2).is_some_and(|m| (1..=12).contains(&m))
        && number(day, 2).is_some_and(|d| (1..=31).contains(&d))
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(stem: &str, text: &str) -> String {
        Post::parse(stem, text).unwrap_err()
    }

    #[test]
    fn reads_the_header_and_the_text() {
        let text =
            "---\ntitle: One: two\nsummary: s\ndraft: true\n---\n# H\n\n```rust\na < b\n```\n";
        let post = Post::parse("2026-12-28-one", text).unwrap();
        assert_eq!((post.title.as_str(), post.date.as_str()), ("One: two", "2026-12-28"));
        assert!(post.draft && post.section() == Section::Writing);
        assert!(post.html.contains("a &lt; b"));
    }

    #[test]
    fn rejects_bad_names_and_headers() {
        let good = "---\ntitle: t\nsummary: s\n---\n";
        for stem in
            ["one", "2026-13-01-a", "2026-12-28", "2026-12-28-", "2026-12-28-Big", "é026-12-28-a"]
        {
            assert!(error(stem, good).contains("name the file"), "{stem}");
        }
        for written in ["soon", "2026-12-28", "2026-12-01"] {
            let text = format!("---\ntitle: t\nsummary: s\nwritten: {written}\n---\n");
            assert!(error("2026-12-28-a", &text).contains("written"), "{written}");
        }
        assert!(error("2026-12-28-a", "text").contains("header"));
        assert!(error("2026-12-28-a", "---\ntitle: t\n---\n").contains("summary"));
        assert!(error("2026-12-28-a", "---\ntitel: t\n---\n").contains("titel"));
        assert!(
            error("2026-12-28-a", "---\ntitle: t\nsummary: s\nversion: v1\n---\n")
                .contains("project")
        );
    }
}
