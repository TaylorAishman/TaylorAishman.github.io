//! Writes the HTML pages of the site: the home page, one page per post, two archives and a feed.
//! Usage: press <repository> <output directory> [--drafts]

mod post;

use std::{collections::HashSet, error::Error, fs, path::Path};

use post::{Post, Section, escape};

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

const SITE: &str = "https://tayloraishman.github.io";
const AUTHOR: &str = "Taylor Aishman";
/// Posts that the home page shows in each section. The archives show all of them.
const RECENT: usize = 5;

fn main() -> Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [root, out, flags @ ..] = args.as_slice() else {
        return Err("usage: press <repository> <output directory> [--drafts]".into());
    };
    let drafts = match flags {
        [] => false,
        [flag] if flag == "--drafts" => true,
        _ => return Err(format!("unknown arguments: {flags:?}").into()),
    };
    let (root, out) = (Path::new(root), Path::new(out));
    let site = Site {
        page: fs::read_to_string(root.join("templates/page.html"))?,
        home: fs::read_to_string(root.join("templates/home.html"))?,
        posts: read_posts(&root.join("posts"), drafts)?,
    };
    for (path, text) in site.files()? {
        let path = out.join(path);
        fs::create_dir_all(path.parent().ok_or("no parent directory")?)?;
        fs::write(path, text)?;
    }
    println!("press: {} posts", site.posts.len());
    Ok(())
}

/// Reads `YYYY-MM-DD-name.md` files, newest first.
fn read_posts(dir: &Path, drafts: bool) -> Result<Vec<Post>> {
    let mut posts = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).ok_or("bad file name")?;
        let post = Post::parse(stem, &fs::read_to_string(&path)?)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if drafts || !post.draft {
            posts.push(post);
        }
    }
    posts.sort_by(|a, b| (&b.date, &b.slug).cmp(&(&a.date, &a.slug)));
    let mut seen = HashSet::new();
    if let Some(post) = posts.iter().find(|p| !seen.insert(p.path())) {
        return Err(format!("two posts have the address {}", post.path()).into());
    }
    Ok(posts)
}

struct Site {
    page: String,
    home: String,
    posts: Vec<Post>,
}

impl Site {
    fn files(&self) -> Result<Vec<(String, String)>> {
        let mut files = vec![("index.html".into(), self.home_page()?)];
        for section in Section::ALL {
            let posts = self.section(section);
            if posts.is_empty() {
                continue;
            }
            let name = section.name();
            files.push((format!("{name}/index.html"), self.archive(section, &posts)?));
            for (i, post) in posts.iter().enumerate() {
                let newer = i.checked_sub(1).map(|i| posts[i]);
                let page = self.post_page(post, newer, posts.get(i + 1).copied())?;
                files.push((format!("{name}/{}/index.html", post.slug), page));
            }
        }
        if !self.posts.is_empty() {
            files.push(("feed.xml".into(), self.feed()));
        }
        Ok(files)
    }

    fn section(&self, section: Section) -> Vec<&Post> {
        self.posts.iter().filter(|p| p.section() == section).collect()
    }

    fn home_page(&self) -> Result<String> {
        let mut main = self.home.clone();
        for section in Section::ALL {
            let posts = self.section(section);
            let html = if posts.is_empty() { String::new() } else { recent(section, &posts) };
            main = fill(&main, &format!("<!-- {} -->", section.name()), &html)?;
        }
        // Each project card holds a marker with its name. A post can name only these projects.
        for post in &self.posts {
            if let Some(project) = &post.project
                && !self.home.contains(&latest_marker(project))
            {
                return Err(format!("{}: no project card for {project}", post.path()).into());
            }
        }
        while let Some((start, project, end)) = find_latest(&main) {
            let html = match self.posts.iter().find(|p| p.project.as_deref() == Some(&project)) {
                Some(p) => format!(
                    "<p class=\"prose-sm\">Latest: <a href=\"{}\">{}</a>, {}</p>",
                    p.path(),
                    escape(&p.title),
                    time(&p.date)
                ),
                None => String::new(),
            };
            main.replace_range(start..end, &html);
        }
        self.page(&Page {
            path: "/",
            title: "Taylor Aishman · Forward Deployed Engineer",
            social: "Taylor Aishman",
            summary: "Forward Deployed Engineer at Rivet Industries. Bay Area, California. Projects and resume.",
            kind: "website",
            tab: None,
            main: &main,
        })
    }

    fn archive(&self, section: Section, posts: &[&Post]) -> Result<String> {
        let main = format!(
            "  <section id=\"{0}\" aria-labelledby=\"{0}-h\">\n    \
             <h1 id=\"{0}-h\" class=\"display-md\">{1}</h1>\n    \
             <p class=\"prose lead\">{2}</p>\n{3}    \
             <p class=\"links more\"><a href=\"/feed.xml\">Atom feed</a></p>\n  </section>\n",
            section.name(),
            section.title(),
            section.summary(),
            list(posts)
        );
        self.page(&Page {
            path: &format!("/{}/", section.name()),
            title: &format!("{} · {AUTHOR}", section.title()),
            social: section.title(),
            summary: section.summary(),
            kind: "website",
            tab: Some(section),
            main: &main,
        })
    }

    fn post_page(&self, post: &Post, newer: Option<&Post>, older: Option<&Post>) -> Result<String> {
        let link = |label: &str, rel: &str, post: Option<&Post>| {
            post.map_or(String::new(), |p| {
                format!("<a rel=\"{rel}\" href=\"{}\">{label}: {}</a>", p.path(), escape(&p.title))
            })
        };
        let section = post.section();
        let main = format!(
            "  <section id=\"post\" aria-labelledby=\"post-h\">\n    <article class=\"post\">\n      \
             <header><h1 id=\"post-h\" class=\"display-md\">{}</h1>\n      \
             <p class=\"byline\">{}{}</p></header>\n      \
             <div class=\"prose\">\n{}</div>\n    </article>\n    \
             <p class=\"links more\">{}{}<a href=\"/{}/\">All {}</a></p>\n  </section>\n",
            escape(&post.title),
            time(&post.date),
            label(post),
            post.html,
            link("Newer", "next", newer),
            link("Older", "prev", older),
            section.name(),
            section.name()
        );
        self.page(&Page {
            path: &post.path(),
            title: &format!("{} · {AUTHOR}", post.title),
            social: &post.title,
            summary: &post.summary,
            kind: "article",
            tab: Some(section),
            main: &main,
        })
    }

    fn page(&self, page: &Page) -> Result<String> {
        let mut tabs = vec!["home", "projects"];
        tabs.extend(
            Section::ALL
                .map(Section::name)
                .iter()
                .filter(|name| self.posts.iter().any(|p| p.section().name() == **name)),
        );
        tabs.push("resume");
        let home = if page.path == "/" { "" } else { "/" };
        let tabs: String = tabs
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let current = page.tab.is_some_and(|t| t.name() == *name);
                format!(
                    "  <a class=\"ph-tab\" href=\"{home}#{name}\"{}><b>{}</b>{name}</a>\n",
                    if current { " aria-current=\"true\"" } else { "" },
                    i + 1
                )
            })
            .collect();
        let feed = if self.posts.is_empty() {
            String::new()
        } else {
            format!(
                "<link rel=\"alternate\" type=\"application/atom+xml\" title=\"{AUTHOR}\" href=\"/feed.xml\">\n"
            )
        };
        let mut html = self.page.clone();
        // The body goes in last, so text in a post can never be taken for a marker.
        for (marker, value) in [
            ("{{title}}", escape(page.title)),
            ("{{social}}", escape(page.social)),
            ("{{summary}}", escape(page.summary)),
            ("{{url}}", format!("{SITE}{}", page.path)),
            ("{{kind}}", page.kind.into()),
            ("{{feed}}", feed),
            ("{{tabs}}", tabs),
            ("{{tab}}", page.tab.map_or(String::new(), |t| format!(" data-tab=\"{}\"", t.name()))),
            ("{{main}}", page.main.into()),
        ] {
            html = fill(&html, marker, &value)?;
        }
        Ok(html)
    }

    fn feed(&self) -> String {
        let mut xml = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n\
             <title>{AUTHOR}</title>\n<id>{SITE}/</id>\n<link href=\"{SITE}/\"/>\n\
             <link rel=\"self\" href=\"{SITE}/feed.xml\"/>\n<author><name>{AUTHOR}</name></author>\n\
             <updated>{}T00:00:00Z</updated>\n",
            self.posts.iter().map(Post::updated).max().unwrap_or_default()
        );
        for post in &self.posts {
            let url = format!("{SITE}{}", post.path());
            // Readers resolve links against xml:base.
            xml += &format!(
                "<entry xml:base=\"{url}\">\n<title>{}</title>\n<id>{url}</id>\n<link href=\"{url}\"/>\n\
                 <published>{}T00:00:00Z</published>\n<updated>{}T00:00:00Z</updated>\n<summary>{}</summary>\n\
                 <content type=\"html\">{}</content>\n</entry>\n",
                escape(&post.title),
                post.date,
                post.updated(),
                escape(&post.summary),
                escape(&post.html)
            );
        }
        xml + "</feed>\n"
    }
}

struct Page<'a> {
    path: &'a str,
    title: &'a str,
    social: &'a str,
    summary: &'a str,
    kind: &'a str,
    tab: Option<Section>,
    main: &'a str,
}

/// Replaces a marker that must occur, in every place where it occurs.
fn fill(text: &str, marker: &str, value: &str) -> Result<String> {
    if !text.contains(marker) {
        return Err(format!("the template has no {marker}").into());
    }
    Ok(text.replace(marker, value))
}

const LATEST: &str = "<!-- latest: ";

fn latest_marker(project: &str) -> String {
    format!("{LATEST}{project} -->")
}

fn find_latest(html: &str) -> Option<(usize, String, usize)> {
    let start = html.find(LATEST)?;
    let from = start + LATEST.len();
    let to = from + html[from..].find(" -->")?;
    Some((start, html[from..to].into(), to + " -->".len()))
}

fn time(date: &str) -> String {
    format!("<time datetime=\"{date}\">{date}</time>")
}

/// The project and version of a post, for the line below its title.
fn label(post: &Post) -> String {
    let mut text = String::new();
    if let Some(project) = &post.project {
        text += &format!(" · {}", escape(project));
    }
    if let Some(version) = &post.version {
        text += &format!(" · <span class=\"nowrap\">release {}</span>", escape(version));
    }
    if let Some(written) = &post.written {
        text += &format!(" · <span class=\"nowrap\">written {}</span>", time(written));
    }
    if post.draft {
        text += " · <span class=\"draft nowrap\">▲ draft</span>";
    }
    text
}

fn list(posts: &[&Post]) -> String {
    let mut html = String::from("    <ul class=\"entries\">\n");
    for post in posts {
        html += &format!(
            "      <li><p class=\"byline\">{}{}</p><div><h3><a href=\"{}\">{}</a></h3>\
             <p class=\"prose-sm\">{}</p></div></li>\n",
            time(&post.date),
            label(post),
            post.path(),
            escape(&post.title),
            escape(&post.summary)
        );
    }
    html + "    </ul>\n"
}

fn recent(section: Section, posts: &[&Post]) -> String {
    let name = section.name();
    let more = if posts.len() > RECENT {
        format!("    <p class=\"links more\"><a href=\"/{name}/\">All {name}</a></p>\n")
    } else {
        String::new()
    };
    format!(
        "<section id=\"{name}\" aria-labelledby=\"{name}-h\">\n    \
         <h2 id=\"{name}-h\" class=\"display-md\">{}</h2>\n{}{more}  </section>",
        section.title(),
        list(&posts[..posts.len().min(RECENT)])
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(posts: &[(&str, &str)]) -> Site {
        Site {
            page: "{{title}}{{social}}{{summary}}{{url}}{{kind}}{{feed}}{{tabs}}{{tab}}{{main}}"
                .into(),
            home: "<!-- latest: Arm --><!-- updates --><!-- writing -->".into(),
            posts: posts.iter().map(|(name, text)| Post::parse(name, text).unwrap()).collect(),
        }
    }

    fn file<'a>(files: &'a [(String, String)], path: &str) -> &'a str {
        &files.iter().find(|(p, _)| p == path).unwrap_or_else(|| panic!("no {path}")).1
    }

    #[test]
    fn a_site_without_posts_has_only_the_home_page() {
        let files = site(&[]).files().unwrap();
        assert_eq!(files.len(), 1);
        assert!(!files[0].1.contains("updates"));
        assert!(files[0].1.contains("<b>3</b>resume"));
    }

    #[test]
    fn a_project_sends_a_post_to_updates_and_to_its_card() {
        let files = site(&[
            ("2026-02-01-b", "---\ntitle: B\nsummary: s\nproject: Arm\nversion: v1\n---\n{{main}}"),
            ("2026-01-01-a", "---\ntitle: A & a\nsummary: s\n---\ntext"),
        ])
        .files()
        .unwrap();
        assert!(file(&files, "index.html").contains("Latest: <a href=\"/updates/b/\">B</a>"));
        assert!(
            file(&files, "updates/b/index.html")
                .contains("Arm · <span class=\"nowrap\">release v1</span>")
        );
        assert!(file(&files, "updates/b/index.html").contains("<p>{{main}}</p>"));
        assert!(file(&files, "writing/a/index.html").contains("A &amp; a"));
        assert!(file(&files, "feed.xml").contains("<updated>2026-02-01T00:00:00Z</updated>"));
    }

    #[test]
    fn a_post_written_later_shows_both_dates() {
        let text = "---\ntitle: A\nsummary: s\nwritten: 2026-03-01\n---\n";
        let files = site(&[("2026-01-01-a", text)]).files().unwrap();
        let page = file(&files, "writing/a/index.html");
        assert!(page.contains("2026-01-01</time>") && page.contains("written <time"));
        let feed = file(&files, "feed.xml");
        assert!(feed.contains("<published>2026-01-01T") && feed.contains("<updated>2026-03-01T"));
    }

    #[test]
    fn an_unknown_project_is_an_error() {
        let site = site(&[("2026-01-01-a", "---\ntitle: A\nsummary: s\nproject: Leg\n---\n")]);
        assert!(site.files().unwrap_err().to_string().contains("no project card for Leg"));
    }
}
