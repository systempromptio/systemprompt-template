// The words of every table, read as the person gets them in each of the four
// languages: every table sits with its three siblings, a translation keeps
// the English placeholders and is not a copy of the English, no word names
// what the software must not be called (platform, framework) or spells the
// brand another way than systemprompt.io, and this computer is named the same
// wherever it is shown. The tables are read from source, so a table no
// view's own parity test covers is held to the same rules.
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

const LANGUAGES: [&str; 4] = ["en", "es", "fr", "nl"];
const TRANSLATED: [&str; 3] = ["es", "fr", "nl"];
const UNTRANSLATED_WORDS: usize = 3;
const WORD_LETTERS: usize = 3;
const AT_LEAST_TABLES: usize = 60;
const AT_LEAST_ARMS: usize = 4000;
const THIS_COMPUTER: &str = "This computer";
const NEVER_SAID: [&str; 4] = ["platform", "plataforma", "plateforme", "framework"];
const MISSPELT: [&str; 3] = ["SystemPrompt", "System Prompt", "Systemprompt"];

type Table = HashMap<String, String>;

struct Words {
    dir: PathBuf,
    by_language: Vec<(&'static str, Table)>,
}

impl Words {
    fn of(&self, language: &str) -> &Table {
        self.by_language
            .iter()
            .find(|(l, _)| *l == language)
            .map_or_else(
                || panic!("{} has no {language} table", self.dir.display()),
                |(_, table)| table,
            )
    }
}

fn roots() -> Vec<PathBuf> {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    [
        "src",
        "../ui-components/src",
        "../ui-sections/src",
        "../../hosts/desktop/src",
    ]
    .iter()
    .map(|path| here.join(path))
    .collect()
}

fn is_language_file(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "rs")
        && path
            .file_stem()
            .and_then(|s| s.to_str())
            .is_some_and(|s| LANGUAGES.contains(&s))
}

fn walk(dir: &Path, found: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let mut holds_one = false;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, found);
        } else if is_language_file(&path) {
            holds_one = true;
        }
    }
    if holds_one {
        found.push(dir.to_path_buf());
    }
}

fn table_dirs() -> Vec<PathBuf> {
    let mut found = Vec::new();
    for root in roots() {
        walk(&root, &mut found);
    }
    found.sort();
    found
}

fn arms(text: &str) -> Table {
    let mut table = Table::new();
    for (at, _) in text.match_indices("=>") {
        let before = text.get(..at).unwrap_or_default().trim_end();
        let start = before
            .char_indices()
            .rev()
            .take_while(|(_, c)| c.is_alphanumeric() || *c == '_')
            .last()
            .map_or(before.len(), |(at, _)| at);
        let key = before.get(start..).unwrap_or_default().to_owned();
        let after = text.get(at + 2..).unwrap_or_default().trim_start();
        let Some(body) = after.strip_prefix('"') else {
            continue;
        };
        let mut value = String::new();
        let mut chars = body.chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => {
                    value.push(c);
                    if let Some(next) = chars.next() {
                        value.push(next);
                    }
                },
                '"' => break,
                _ => value.push(c),
            }
        }
        if !key.is_empty() {
            table.insert(key, value);
        }
    }
    table
}

fn load(dir: &Path) -> Words {
    let by_language = LANGUAGES
        .iter()
        .map(|language| {
            let path = dir.join(format!("{language}.rs"));
            let text =
                fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            (*language, arms(&text))
        })
        .collect();
    Words {
        dir: dir.to_path_buf(),
        by_language,
    }
}

fn every_table() -> Vec<Words> {
    table_dirs().iter().map(|dir| load(dir)).collect()
}

fn split_placeholders(text: &str) -> (Vec<String>, String) {
    let mut names = Vec::new();
    let mut rest = String::new();
    let mut tail = text;
    while let Some(start) = tail.find("{{") {
        rest.push_str(tail.get(..start).unwrap_or_default());
        let inner = tail.get(start + 2..).unwrap_or_default();
        if let Some(end) = inner.find("}}") {
            names.push(inner.get(..end).unwrap_or_default().to_owned());
            tail = inner.get(end + 2..).unwrap_or_default();
            rest.push(' ');
        } else {
            tail = inner;
        }
    }
    rest.push_str(tail);
    names.sort();
    (names, rest)
}

fn reads_as_words(text: &str) -> usize {
    split_placeholders(text)
        .1
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|word| word.len() >= WORD_LETTERS)
        .count()
}

fn single_brace(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    (0..chars.len()).any(|i| {
        let opens = chars.get(i) == Some(&'{');
        let doubled = i
            .checked_sub(1)
            .and_then(|before| chars.get(before))
            .is_some_and(|c| *c == '{');
        let name = chars
            .iter()
            .skip(i + 1)
            .take_while(|c| c.is_ascii_alphabetic())
            .count();
        opens
            && !doubled
            && name > 0
            && chars.get(i + 1 + name) == Some(&'}')
            && chars.get(i + 2 + name) != Some(&'}')
    })
}

fn named(words: &Words, key: &str) -> String {
    format!("{} {key}", words.dir.display())
}

#[test]
fn the_tables_are_found_and_read() {
    let all = every_table();
    let arms: usize = all.iter().map(|w| w.of("en").len()).sum();
    assert!(all.len() >= AT_LEAST_TABLES, "{} tables", all.len());
    assert!(arms >= AT_LEAST_ARMS, "{arms} English words");
}

#[test]
fn every_table_sits_with_its_three_siblings() {
    let mut missing = Vec::new();
    for dir in table_dirs() {
        for language in LANGUAGES {
            if !dir.join(format!("{language}.rs")).is_file() {
                missing.push(format!("{} has no {language}.rs", dir.display()));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn a_translation_keeps_the_english_placeholders() {
    let mut wrong = Vec::new();
    for words in every_table() {
        for (key, english) in words.of("en") {
            let want = split_placeholders(english).0;
            for language in TRANSLATED {
                if let Some(text) = words.of(language).get(key)
                    && split_placeholders(text).0 != want
                {
                    wrong.push(format!("{} in {language}", named(&words, key)));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_translation_is_not_a_copy_of_the_english() {
    let mut copied = Vec::new();
    for words in every_table() {
        for (key, english) in words.of("en") {
            for language in TRANSLATED {
                if words.of(language).get(key) == Some(english)
                    && !english.contains("://")
                    && reads_as_words(english) >= UNTRANSLATED_WORDS
                {
                    copied.push(format!("{} in {language}: {english}", named(&words, key)));
                }
            }
        }
    }
    assert!(copied.is_empty(), "{copied:#?}");
}

#[test]
fn no_word_has_a_single_brace_placeholder() {
    let mut wrong = Vec::new();
    for words in every_table() {
        for language in LANGUAGES {
            for (key, text) in words.of(language) {
                if single_brace(text) {
                    wrong.push(format!("{} in {language}: {text}", named(&words, key)));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn no_word_calls_the_software_a_platform_or_a_framework() {
    let mut said = Vec::new();
    for words in every_table() {
        for language in LANGUAGES {
            for (key, text) in words.of(language) {
                let lower = text.to_lowercase();
                if NEVER_SAID.iter().any(|never| lower.contains(never)) {
                    said.push(format!("{} in {language}: {text}", named(&words, key)));
                }
            }
        }
    }
    assert!(said.is_empty(), "{said:#?}");
}

#[test]
fn no_word_spells_the_brand_another_way_than_systemprompt_io() {
    let mut said = Vec::new();
    for words in every_table() {
        for language in LANGUAGES {
            for (key, text) in words.of(language) {
                if MISSPELT.iter().any(|spelling| text.contains(spelling)) {
                    said.push(format!("{} in {language}: {text}", named(&words, key)));
                }
            }
        }
    }
    assert!(said.is_empty(), "{said:#?}");
}

#[test]
fn this_computer_is_named_the_same_wherever_it_is_shown_in_each_language() {
    let tables = every_table();
    let places: Vec<(&Words, &String)> = tables
        .iter()
        .flat_map(|words| {
            words
                .of("en")
                .iter()
                .filter(|(_, text)| text.as_str() == THIS_COMPUTER)
                .map(move |(key, _)| (words, key))
        })
        .collect();
    assert!(places.len() >= 2, "{} places say it", places.len());
    for language in TRANSLATED {
        let said: BTreeSet<&str> = places
            .iter()
            .filter_map(|(words, key)| words.of(language).get(*key))
            .map(String::as_str)
            .collect();
        assert_eq!(said.len(), 1, "{language} says it as {said:?}");
        assert!(
            !said.contains(THIS_COMPUTER),
            "{language} left it in English"
        );
    }
}
