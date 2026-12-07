//! The helper is what every source test of the workspace stands on, so it is tested hard
//! (RFC-064 §9f.6): above all that **code after a test module is still seen**.

use super::{production_lines, without_test_modules};

#[test]
fn code_after_a_test_module_is_found() {
    // The shape the old cut-at-the-first-`#[cfg(test)]` could not see.
    let src = "fn first() {}\n\n#[cfg(test)]\nmod tests {\n    fn t() {}\n}\n\nfn after_the_tests() { forbidden_call(); }\n";
    let kept = without_test_modules(src);
    assert!(kept.contains("fn first()"));
    assert!(kept.contains("forbidden_call()"), "{kept}");
    assert!(!kept.contains("fn t()"), "{kept}");
}

#[test]
fn a_file_module_declaration_is_removed_and_the_code_after_it_stays() {
    let src = "fn a() {}\n#[cfg(test)]\nmod tests;\nfn b() {}\n";
    let kept = without_test_modules(src);
    assert!(!kept.contains("mod tests"), "{kept}");
    assert!(kept.contains("fn a()") && kept.contains("fn b()"));
}

#[test]
fn other_cfg_test_items_are_not_modules_and_stay() {
    let src =
        "#[cfg(test)]\nfn only_in_tests() { marker(); }\n#[cfg(test)]\nuse x::y;\nfn p() {}\n";
    let kept = without_test_modules(src);
    assert!(
        kept.contains("only_in_tests") && kept.contains("use x::y") && kept.contains("fn p()"),
        "{kept}"
    );
}

#[test]
fn a_module_with_more_attributes_and_a_visibility_is_removed() {
    for head in [
        "#[cfg(test)]\n#[allow(dead_code)]\nmod t {",
        "#[cfg(test)]\npub(crate) mod t {",
        "#[cfg(test)]\n#[path = \"x.rs\"]\nmod t {",
        "#[cfg(test)] mod t {",
    ] {
        let src = format!("fn a() {{}}\n{head}\n    fn inside() {{}}\n}}\nfn b() {{}}\n");
        let kept = without_test_modules(&src);
        assert!(!kept.contains("inside"), "{head:?}: {kept}");
        assert!(
            kept.contains("fn a()") && kept.contains("fn b()"),
            "{head:?}: {kept}"
        );
    }
}

#[test]
fn braces_in_strings_chars_comments_and_raw_strings_do_not_end_a_module() {
    let src = r##"
fn a() {}
#[cfg(test)]
mod tests {
    const S: &str = "}";
    const C: char = '}';
    const E: char = '\'';
    const R: &str = r#"} "quoted" {"#;
    // }
    /* } /* nested } */ } */
    fn inside<'a>(x: &'a str) -> &'a str { x }
}
fn after() { marker(); }
"##;
    let kept = without_test_modules(src);
    assert!(!kept.contains("inside"), "{kept}");
    assert!(kept.contains("fn after()"), "{kept}");
}

#[test]
fn a_cfg_test_that_is_only_written_in_a_comment_or_a_string_is_not_one() {
    let src = "// #[cfg(test)]\nfn a() { let s = \"#[cfg(test)] mod x {\"; }\nfn b() {}\n";
    assert_eq!(without_test_modules(src), src);
}

#[test]
fn line_numbers_are_kept() {
    let src = "fn a() {}\n#[cfg(test)]\nmod tests {\n    fn t() {}\n}\nfn after() {}\n";
    let lines = production_lines(src);
    let after = lines.iter().find(|(_, l)| l.contains("fn after")).unwrap();
    assert_eq!(after.0, 6, "{lines:?}");
}

#[test]
fn comment_lines_are_not_code_and_crlf_is_read_as_lf() {
    let src = "// forbidden()\r\n/// forbidden()\r\nfn a() { forbidden(); }\r\n";
    let lines = production_lines(src);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0], (3, "fn a() { forbidden(); }".to_string()));
}

#[test]
fn the_workspace_own_files_are_read_without_losing_their_code() {
    // Every `.rs` file of the workspace passes through the helper without a panic, and a file
    // with no test module comes back as it is (line endings aside).
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    let mut files = Vec::new();
    walk(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates"),
        &mut files,
    );
    assert!(files.len() > 100, "{} files", files.len());
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let kept = without_test_modules(&text);
        assert_eq!(
            kept.lines().count(),
            text.replace("\r\n", "\n").lines().count(),
            "{}",
            file.display()
        );
        if !text.contains("#[cfg(test)]") {
            assert_eq!(kept, text.replace("\r\n", "\n"), "{}", file.display());
        }
    }
}

/// **Every source test uses the helper** (RFC-064 §9f.6): none of the workspace's tests cuts a
/// file at its first test attribute again, which is how code written after a test module became
/// invisible to a rule. The needles are built from pieces so that this file is not a hit.
#[test]
fn no_test_in_the_workspace_cuts_a_file_at_its_first_test_attribute() {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    let attribute = ["#[cfg(", "test)]"].concat();
    let cuts = [
        format!("split(\"{attribute}\")"),
        format!("find(\"{attribute}\")"),
        format!("== \"{attribute}\""),
        format!("!= \"{attribute}\""),
    ];
    let mut files = Vec::new();
    walk(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates"),
        &mut files,
    );
    let mut offenders = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for (n, line) in text.lines().enumerate() {
            if cuts.iter().any(|c| line.contains(c.as_str())) {
                offenders.push(format!("{}:{}: {}", file.display(), n + 1, line.trim()));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "read source through omriss_source_text::without_test_modules:\n{}",
        offenders.join("\n")
    );
}
