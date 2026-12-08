#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentationEntry {
    pub section: String,
    pub title: String,
    pub content: String,
    pub order: usize,
}

#[derive(Debug, Default)]
pub struct DocsCompiler {
    entries: Vec<DocumentationEntry>,
}

/// A heading extracted from markdown-ish content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub level: usize,
    pub text: String,
    pub anchor: String,
}

/// Extract `#`-style headings; anchor = github-style slug.
pub fn extract_headings(content: &str) -> Vec<Heading> {
    let mut out = Vec::new();
    for line in content.lines() {
        let t = line.trim_start();
        let hashes = t.chars().take_while(|c| *c == '#').count();
        if hashes == 0 || hashes > 6 {
            continue;
        }
        let rest = t[hashes..].trim();
        if rest.is_empty() {
            continue;
        }
        out.push(Heading {
            level: hashes,
            text: rest.to_string(),
            anchor: slugify(rest),
        });
    }
    out
}

/// GitHub-style anchor slug.
pub fn slugify(text: &str) -> String {
    let mut s = String::new();
    let mut dash = false;
    for c in text.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            if dash && !s.is_empty() {
                s.push('-');
            }
            dash = false;
            s.push(c);
        } else {
            dash = true;
        }
    }
    s
}

/// `[text](target)` markdown links.
pub fn extract_links(content: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let bytes = content.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'[' {
            if let Some(close) = content[i..].find("](") {
                let text_end = i + close;
                let text = &content[i + 1..text_end];
                let rest = &content[text_end + 2..];
                if let Some(end) = rest.find(')') {
                    let target = &rest[..end];
                    out.push((text.to_string(), target.to_string()));
                    i = text_end + 2 + end + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

impl DocsCompiler {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn add_doc(&mut self, section: &str, title: &str, content: &str) {
        self.entries.push(DocumentationEntry {
            section: section.to_string(),
            title: title.to_string(),
            content: content.to_string(),
            order: self.entries.len(),
        });
    }

    pub fn find_by_section(&self, section: &str) -> Vec<&DocumentationEntry> {
        self.entries
            .iter()
            .filter(|e| e.section == section)
            .collect()
    }

    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// All entries sorted by section then order.
    pub fn sorted(&self) -> Vec<&DocumentationEntry> {
        let mut v: Vec<&DocumentationEntry> = self.entries.iter().collect();
        v.sort_by(|a, b| a.section.cmp(&b.section).then(a.order.cmp(&b.order)));
        v
    }

    /// Table of contents lines: "- [Title](#anchor)" per entry.
    pub fn toc(&self) -> String {
        let mut s = String::new();
        for e in self.sorted() {
            s.push_str(&format!(
                "- [{}]({}) — {}\n",
                e.title,
                slugify(&e.title),
                e.section
            ));
        }
        s
    }

    /// Compile all docs into one markdown document.
    pub fn compile(&self) -> String {
        let mut out = String::from("# Documentation\n\n");
        let mut last_section = String::new();
        for e in self.sorted() {
            if e.section != last_section {
                out.push_str(&format!("\n## {}\n\n", e.section));
                last_section = e.section.clone();
            }
            out.push_str(&format!("### {}\n\n{}\n\n", e.title, e.content));
        }
        out
    }

    /// Broken-link report: relative .md targets that don't match
    /// any entry title-slug or section.
    pub fn broken_links(&self) -> Vec<String> {
        let mut known: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for e in &self.entries {
            known.insert(slugify(&e.title));
            known.insert(slugify(&e.section));
            for h in extract_headings(&e.content) {
                known.insert(h.anchor);
            }
        }
        let mut bad = Vec::new();
        for e in &self.entries {
            for (text, target) in extract_links(&e.content) {
                if target.starts_with("http")
                    || target.starts_with('#')
                    || target.starts_with("mailto:")
                {
                    continue;
                }
                let slug = slugify(target.trim_end_matches(".md"));
                if !known.contains(&slug) {
                    bad.push(format!("{}: [{}]({}) — unresolved", e.title, text, target));
                }
            }
        }
        bad
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_docs_compiler_aaa() {
        // Arrange
        let mut compiler = DocsCompiler::new();
        // Act
        compiler.add_doc("Admin", "Networking", "Configure interface via agy");
        compiler.add_doc("Admin", "Security", "Enable pledge and unveil");
        compiler.add_doc("User", "Desktop", "Customize theme and panels");
        // Assert
        assert_eq!(compiler.entry_count(), 3);
        let admin_docs = compiler.find_by_section("Admin");
        assert_eq!(admin_docs.len(), 2);
        assert_eq!(admin_docs[0].title, "Networking");
    }
}

#[cfg(test)]
mod extra_tests {
    use super::*;

    #[test]
    fn headings_and_slug() {
        let hs = extract_headings("# Title\n## Sub Section!\ntext\n### Deep");
        assert_eq!(hs.len(), 3);
        assert_eq!(hs[1].anchor, "sub-section");
        assert_eq!(hs[1].level, 2);
    }

    #[test]
    fn compile_and_links() {
        let mut d = DocsCompiler::new();
        d.add_doc(
            "install",
            "Install Guide",
            "See [Partitioning](partitioning).",
        );
        d.add_doc("advanced", "Partitioning", "# Partitions\nbody");
        let out = d.compile();
        assert!(out.contains("## install"));
        assert!(d.broken_links().is_empty());
        assert!(d.toc().contains("Install Guide"));
    }

    #[test]
    fn detects_broken() {
        let mut d = DocsCompiler::new();
        d.add_doc("s", "T", "link to [Nowhere](nowhere).");
        assert_eq!(d.broken_links().len(), 1);
    }
}
