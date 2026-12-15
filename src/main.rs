//! ovia-inc-site-check: one-binary site preflight.
//!
//! Scans a site directory (or a single HTML file) and reports, per page:
//! favicon tags and the files they point at, the five-file favicon set,
//! broken local links, em dashes in visible copy, and placeholder text.
//! With --ovia, the OVIA master block strings join the check.
//!
//! No dependencies, no network, no account. Exit code 0 means clean,
//! 1 means findings, 2 means the check could not run.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const FAVICON_SET: [&str; 5] = [
    "favicon.ico",
    "favicon-white.ico",
    "favicon-32.png",
    "favicon-32-white.png",
    "apple-touch-icon.png",
];

const OVIA_MASTER: [&str; 4] = [
    "Designed in the Studio. Proven in the Lab.",
    "Got questions?",
    "#toyoursatisfaction",
    "OVIA",
];

const PLACEHOLDERS: [&str; 4] = ["lorem ipsum", "example servicew", "todo:", "placeholder"];

#[derive(Debug, Default)]
struct Finding {
    file: String,
    check: &'static str,
    detail: String,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut ovia = false;
    let mut json = false;
    let mut target: Option<PathBuf> = None;
    for arg in &args {
        match arg.as_str() {
            "--ovia" => ovia = true,
            "--json" => json = true,
            "--help" | "-h" => {
                print_help();
                return ExitCode::from(0);
            }
            other if other.starts_with("--") => {
                eprintln!("unknown option: {other}");
                print_help();
                return ExitCode::from(2);
            }
            other => target = Some(PathBuf::from(other)),
        }
    }
    let Some(target) = target else {
        print_help();
        return ExitCode::from(2);
    };
    if !target.exists() {
        eprintln!("not found: {}", target.display());
        return ExitCode::from(2);
    }

    let pages = collect_pages(&target);
    if pages.is_empty() {
        eprintln!("no HTML pages under {}", target.display());
        return ExitCode::from(2);
    }

    let mut findings: Vec<Finding> = Vec::new();
    for page in &pages {
        check_page(page, ovia, &mut findings);
    }
    // The five-file set lives beside the pages, checked once per directory.
    let mut dirs: Vec<PathBuf> = Vec::new();
    for page in &pages {
        if let Some(dir) = page.parent() {
            if !dirs.iter().any(|d| d == dir) {
                dirs.push(dir.to_path_buf());
            }
        }
    }
    for dir in &dirs {
        for name in FAVICON_SET {
            if !dir.join(name).exists() {
                findings.push(Finding {
                    file: dir.display().to_string(),
                    check: "favicon-set",
                    detail: format!("missing {name}"),
                });
            }
        }
    }

    if json {
        print_json(&pages, &findings);
    } else {
        print_report(&pages, &findings);
    }
    if findings.is_empty() {
        ExitCode::from(0)
    } else {
        ExitCode::from(1)
    }
}

fn print_help() {
    println!("ovia-inc-site-check [--ovia] [--json] <site-dir-or-html-file>");
    println!();
    println!("Checks favicon tags and files, the five-file favicon set,");
    println!("broken local links, em dashes, and placeholder text.");
    println!("--ovia adds the OVIA master block strings.");
    println!("--json prints findings as JSON for scripts and registers.");
}

fn collect_pages(target: &Path) -> Vec<PathBuf> {
    let mut pages = Vec::new();
    if target.is_file() {
        pages.push(target.to_path_buf());
        return pages;
    }
    collect_into(target, &mut pages);
    pages.sort();
    pages
}

fn collect_into(dir: &Path, pages: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name != "node_modules" && name != "target" && !name.starts_with('.') {
                collect_into(&path, pages);
            }
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm"))
        {
            pages.push(path);
        }
    }
}

fn check_page(page: &Path, ovia: bool, findings: &mut Vec<Finding>) {
    let label = page.display().to_string();
    let Ok(html) = fs::read_to_string(page) else {
        findings.push(Finding {
            file: label,
            check: "read",
            detail: "page could not be read as UTF-8".to_string(),
        });
        return;
    };
    let lower = html.to_lowercase();
    let dir = page.parent().unwrap_or_else(|| Path::new("."));

    // Favicon tags: at least one rel="icon" or rel="apple-touch-icon",
    // and every local icon target must exist on disk.
    let icon_hrefs = icon_hrefs(&lower);
    if icon_hrefs.is_empty() {
        findings.push(Finding {
            file: label.clone(),
            check: "favicon-tag",
            detail: "no icon link tag in the head".to_string(),
        });
    }
    for href in &icon_hrefs {
        if let Some(local) = local_target(href) {
            if !dir.join(&local).exists() {
                findings.push(Finding {
                    file: label.clone(),
                    check: "favicon-file",
                    detail: format!("icon tag points at missing file {local}"),
                });
            }
        }
    }
    // Every file in the set that exists should also be referenced,
    // the exact defect that left two icons unreferenced on Dec 12.
    for name in FAVICON_SET {
        if dir.join(name).exists() && !lower.contains(name) {
            findings.push(Finding {
                file: label.clone(),
                check: "favicon-unreferenced",
                detail: format!("{name} exists but no tag references it"),
            });
        }
    }

    // Broken local links and assets.
    for href in attr_values(&lower, "href")
        .into_iter()
        .chain(attr_values(&lower, "src"))
    {
        if let Some(local) = local_target(&href) {
            let clean = local.split(['#', '?']).next().unwrap_or("");
            if !clean.is_empty() && !dir.join(clean).exists() {
                findings.push(Finding {
                    file: label.clone(),
                    check: "broken-link",
                    detail: format!("missing local target {clean}"),
                });
            }
        }
    }

    // Copy basics.
    let em_dashes = html.matches('\u{2014}').count();
    if em_dashes > 0 {
        findings.push(Finding {
            file: label.clone(),
            check: "em-dash",
            detail: format!("{em_dashes} em dash(es) in the page"),
        });
    }
    for word in PLACEHOLDERS {
        if lower.contains(word) {
            findings.push(Finding {
                file: label.clone(),
                check: "placeholder",
                detail: format!("placeholder text found: {word}"),
            });
        }
    }
    if ovia {
        for needle in OVIA_MASTER {
            if !html.contains(needle) {
                findings.push(Finding {
                    file: label.clone(),
                    check: "ovia-master",
                    detail: format!("master block string missing: {needle}"),
                });
            }
        }
    }
}

/// href values of link tags whose rel names an icon.
fn icon_hrefs(lower_html: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = lower_html;
    while let Some(start) = rest.find("<link") {
        let after = &rest[start..];
        let end = after.find('>').unwrap_or(after.len());
        let tag = &after[..end];
        if tag.contains("rel=\"icon\"")
            || tag.contains("rel='icon'")
            || tag.contains("apple-touch-icon")
            || tag.contains("shortcut icon")
        {
            if let Some(href) = attr_in_tag(tag, "href") {
                out.push(href);
            }
        }
        rest = &after[end..];
    }
    out
}

fn attr_in_tag(tag: &str, attr: &str) -> Option<String> {
    for quote in ['"', '\''] {
        let needle = format!("{attr}={quote}");
        if let Some(start) = tag.find(&needle) {
            let value = &tag[start + needle.len()..];
            if let Some(end) = value.find(quote) {
                return Some(value[..end].to_string());
            }
        }
    }
    None
}

fn attr_values(lower_html: &str, attr: &str) -> Vec<String> {
    let mut out = Vec::new();
    for quote in ['"', '\''] {
        let needle = format!("{attr}={quote}");
        let mut rest = lower_html;
        while let Some(start) = rest.find(&needle) {
            let value = &rest[start + needle.len()..];
            match value.find(quote) {
                Some(end) => {
                    out.push(value[..end].to_string());
                    rest = &value[end..];
                }
                None => break,
            }
        }
    }
    out
}

/// The on-disk path for a local reference, or None for anything remote,
/// anchored, or scheme-based.
fn local_target(href: &str) -> Option<String> {
    let href = href.trim();
    if href.is_empty()
        || href.starts_with('#')
        || href.starts_with("//")
        || href.contains("://")
        || href.starts_with("mailto:")
        || href.starts_with("tel:")
        || href.starts_with("data:")
        || href.starts_with("javascript:")
    {
        return None;
    }
    Some(href.trim_start_matches('/').to_string())
}

fn print_report(pages: &[PathBuf], findings: &[Finding]) {
    println!("pages checked: {}", pages.len());
    if findings.is_empty() {
        println!("verdict: Pass, no findings");
        return;
    }
    for finding in findings {
        println!("FAIL [{}] {}: {}", finding.check, finding.file, finding.detail);
    }
    println!("verdict: Fix, {} finding(s)", findings.len());
}

fn print_json(pages: &[PathBuf], findings: &[Finding]) {
    println!("{{\"pages\":{},\"findings\":[", pages.len());
    for (i, finding) in findings.iter().enumerate() {
        let comma = if i + 1 < findings.len() { "," } else { "" };
        println!(
            "{{\"file\":{},\"check\":{},\"detail\":{}}}{comma}",
            json_string(&finding.file),
            json_string(finding.check),
            json_string(&finding.detail)
        );
    }
    println!("]}}");
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_tags_are_found() {
        let html = "<link rel=\"icon\" href=\"favicon.ico\">\
                    <link rel=\"stylesheet\" href=\"style.css\">\
                    <link rel=\"apple-touch-icon\" href=\"apple-touch-icon.png\">";
        assert_eq!(icon_hrefs(html), vec!["favicon.ico", "apple-touch-icon.png"]);
    }

    #[test]
    fn remote_and_anchor_links_are_not_local() {
        assert_eq!(local_target("https://example.com/x"), None);
        assert_eq!(local_target("#doc-card"), None);
        assert_eq!(local_target("mailto:a@b.c"), None);
        assert_eq!(local_target("assets/logo.png"), Some("assets/logo.png".into()));
    }

    #[test]
    fn json_escapes_quotes() {
        assert_eq!(json_string("a\"b"), "\"a\\\"b\"");
    }
}
