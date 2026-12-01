//! Citation-key generation and collision handling.
//!
//! Scheme (see `docs/DATA-MODEL.md`): `<lastname><year><titleword>`, all lowercase ASCII.
//! First author's family name (ASCII-folded), 4-digit year (`nodate` if absent), first
//! significant title word. With no author the title word takes the lastname slot. On
//! collision the first claimant keeps the bare key; later ones get a `b`/`c`/… suffix.

use std::collections::HashSet;

use crate::error::{BibError, Result};

/// Leading articles skipped when picking the first "significant" title word. A pragmatic
/// multi-language set; extend as needed.
const ARTICLES: &[&str] = &[
    "a", "an", "the", "le", "la", "les", "un", "une", "der", "die", "das", "el", "los", "las",
    "il", "lo", "gli", "i", "os", "as", "de", "het", "een",
];

/// Romanisation for a lowercase Cyrillic, Greek or Hebrew letter (a simplified, key-oriented
/// scheme — legible and stable, not a scholarly standard); `""` for anything else.
fn transliterate(c: char) -> &'static str {
    match c {
        // Cyrillic (Russian + Ukrainian/Belarusian extras)
        'а' => "a",
        'б' => "b",
        'в' => "v",
        'г' | 'ґ' => "g",
        'д' => "d",
        'е' | 'ё' | 'э' | 'є' => "e",
        'ж' => "zh",
        'з' => "z",
        'и' | 'і' => "i",
        'й' | 'ы' => "y",
        'ї' => "yi",
        'к' => "k",
        'л' => "l",
        'м' => "m",
        'н' => "n",
        'о' => "o",
        'п' => "p",
        'р' => "r",
        'с' => "s",
        'т' => "t",
        'у' | 'ў' => "u",
        'ф' => "f",
        'х' => "kh",
        'ц' => "ts",
        'ч' => "ch",
        'ш' => "sh",
        'щ' => "shch",
        'ю' => "yu",
        'я' => "ya",
        'ъ' | 'ь' => "",
        // Greek (accents folded)
        'α' | 'ά' => "a",
        'β' => "b",
        'γ' => "g",
        'δ' => "d",
        'ε' | 'έ' => "e",
        'ζ' => "z",
        'η' | 'ή' => "e",
        'θ' => "th",
        'ι' | 'ί' | 'ϊ' | 'ΐ' => "i",
        'κ' => "k",
        'λ' => "l",
        'μ' => "m",
        'ν' => "n",
        'ξ' => "x",
        'ο' | 'ό' => "o",
        'π' => "p",
        'ρ' => "r",
        'σ' | 'ς' => "s",
        'τ' => "t",
        'υ' | 'ύ' | 'ϋ' | 'ΰ' => "y",
        'φ' => "f",
        'χ' => "ch",
        'ψ' => "ps",
        'ω' | 'ώ' => "o",
        // Hebrew consonants (vowel points and guttural aleph/ayin dropped)
        'ב' => "b",
        'ג' => "g",
        'ד' => "d",
        'ה' => "h",
        'ו' => "v",
        'ז' => "z",
        'ח' => "h",
        'ט' => "t",
        'י' => "y",
        'כ' | 'ך' => "k",
        'ל' => "l",
        'מ' | 'ם' => "m",
        'נ' | 'ן' => "n",
        'ס' => "s",
        'פ' | 'ף' => "p",
        'צ' | 'ץ' => "ts",
        'ק' => "q",
        'ר' => "r",
        'ש' => "sh",
        'ת' => "t",
        _ => "",
    }
}

/// Fold a string to lowercase ASCII alphanumerics, mapping common Latin diacritics to
/// their base letter and dropping everything else (spaces, punctuation, unmapped
/// non-ASCII). `"Gutiérrez"` → `"gutierrez"`, `"The Destiny"` → `"thedestiny"`.
pub fn ascii_fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            continue;
        }
        if ch.is_ascii() {
            // ASCII punctuation / whitespace: drop.
            continue;
        }
        let lc = ch.to_lowercase().next().unwrap_or(ch);
        match lc {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => out.push('a'),
            'æ' => out.push_str("ae"),
            'ç' | 'ć' | 'č' | 'ċ' => out.push('c'),
            'ď' | 'đ' | 'ð' => out.push('d'),
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => out.push('e'),
            'ĝ' | 'ğ' | 'ġ' | 'ģ' => out.push('g'),
            'ì' | 'í' | 'î' | 'ï' | 'ī' | 'ĭ' | 'į' | 'ı' => out.push('i'),
            'ĵ' => out.push('j'),
            'ķ' => out.push('k'),
            'ĺ' | 'ļ' | 'ľ' | 'ł' => out.push('l'),
            'ñ' | 'ń' | 'ņ' | 'ň' => out.push('n'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => out.push('o'),
            'œ' => out.push_str("oe"),
            'ŕ' | 'ř' | 'ŗ' => out.push('r'),
            'ś' | 'š' | 'ş' | 'ș' => out.push('s'),
            'ß' => out.push_str("ss"),
            'ţ' | 'ť' | 'ț' => out.push('t'),
            'þ' => out.push_str("th"),
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => out.push('u'),
            'ý' | 'ÿ' => out.push('y'),
            'ź' | 'ž' | 'ż' => out.push('z'),
            other => {
                // Cyrillic / Greek / Hebrew are transliterated rather than dropped — an
                // entry whose author and title are wholly in one of those scripts (a
                // Berdyaev in Russian, a Greek NT) used to fold to nothing and could not be
                // added at all. Anything still unmapped (CJK, …) is dropped.
                out.push_str(transliterate(other));
            }
        }
    }
    out
}

/// Fold text for *matching what someone types against what is stored*: lowercase, accents
/// removed (`Žižek` → `zizek`), Cyrillic/Greek/Hebrew transliterated like citation keys are,
/// and every run of punctuation or whitespace collapsed to one space so word boundaries survive
/// (unlike [`ascii_fold`], which drops them). Characters with no Latin fold (CJK, …) are kept
/// as themselves, lowercased, so they stay searchable.
pub fn search_fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut pending_space = false;
    let push = |out: &mut String, text: &str, pending_space: &mut bool| {
        if *pending_space && !out.is_empty() {
            out.push(' ');
        }
        *pending_space = false;
        out.push_str(text);
    };
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            push(
                &mut out,
                &ch.to_ascii_lowercase().to_string(),
                &mut pending_space,
            );
        } else if ch.is_ascii() || ch.is_whitespace() {
            pending_space = true;
        } else {
            let folded = ascii_fold(&ch.to_string());
            if folded.is_empty() {
                let lower: String = ch.to_lowercase().collect();
                if ch.is_alphanumeric() {
                    push(&mut out, &lower, &mut pending_space);
                } else {
                    pending_space = true;
                }
            } else {
                push(&mut out, &folded, &mut pending_space);
            }
        }
    }
    out
}

/// Whether every word the user typed (`query`) appears somewhere in `haystack`, ignoring case
/// and accents and word order — so `zizek` finds `Žižek, Slavoj`, `black power` finds
/// `Black Theology and Black Power`, and a half-typed `dosto` finds `Dostoevsky`. An empty
/// query matches everything. `haystack` should already be [`search_fold`]ed (fold once per
/// entry, not once per keystroke).
pub fn matches_all_words(haystack_folded: &str, query: &str) -> bool {
    search_fold(query)
        .split_whitespace()
        .all(|word| haystack_folded.contains(word))
}

/// The first significant word of a title, already ASCII-folded. Skips a leading article.
fn first_significant_word(title: &str) -> Option<String> {
    let words: Vec<&str> = title.split_whitespace().collect();
    for w in &words {
        let folded = ascii_fold(w);
        if folded.is_empty() || ARTICLES.contains(&folded.as_str()) {
            continue;
        }
        return Some(folded);
    }
    // Title was all articles / unfoldable: fall back to the first foldable word.
    words
        .iter()
        .filter_map(|w| {
            let f = ascii_fold(w);
            if f.is_empty() {
                None
            } else {
                Some(f)
            }
        })
        .next()
}

/// Build the base (unsuffixed) citation key from an entry's parts.
///
/// - `family` — first author's family name, if any.
/// - `year` — publication year, if any (`nodate` otherwise).
/// - `title` — the title, if any.
///
/// With an author, the key is `<family><year><titleword>`. With no author, the first
/// significant title word takes the lastname slot: `<titleword><year>`. With neither
/// author nor title, the entry is unkeyable.
pub fn generate_base_key(
    family: Option<&str>,
    year: Option<i32>,
    title: Option<&str>,
) -> Result<String> {
    let year_part = year
        .map(|y| y.to_string())
        .unwrap_or_else(|| "nodate".to_string());

    let family_folded = family.map(ascii_fold).filter(|s| !s.is_empty());
    let title_word = title.and_then(first_significant_word);

    // Author/title present but nothing in them survives folding (e.g. entirely CJK): still
    // keyable — `entry<year>` (collision-suffixed as usual) rather than refusing the entry.
    let has_text =
        family.is_some_and(|f| !f.trim().is_empty()) || title.is_some_and(|t| !t.trim().is_empty());

    match (family_folded, title_word) {
        (Some(fam), Some(word)) => Ok(format!("{fam}{year_part}{word}")),
        (Some(fam), None) => Ok(format!("{fam}{year_part}")),
        (None, Some(word)) => Ok(format!("{word}{year_part}")),
        (None, None) if has_text => Ok(format!("entry{year_part}")),
        (None, None) => Err(BibError::UnkeyableEntry),
    }
}

/// A base (unsuffixed) node slug from a node's `label` (`docs/M3-SPEC.md` §1). ASCII-folded,
/// lowercase, hyphen-separated words — e.g. `"Augustine of Hippo"` → `"augustine-of-hippo"`,
/// `"Divine Simplicity"` → `"divine-simplicity"`. Mirrors citation-key discipline (folded,
/// lowercase, stable once assigned) but keeps word boundaries as hyphens so a multi-word
/// concept stays legible. A label that folds to nothing yields `"node"` as a last resort.
///
/// Collision suffixing reuses [`assign_key`], exactly as citation keys do, so the caller
/// passes this base plus the set of taken slugs.
pub fn node_slug(label: &str) -> String {
    let slug = label
        .split_whitespace()
        .map(ascii_fold)
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if slug.is_empty() {
        "node".to_string()
    } else {
        slug
    }
}

/// Bijective base-25 suffix over `b..z`: 1→"b", 2→"c", … 25→"z", 26→"bb", …
/// Starts at `b` so a suffixed key is always visually distinct from the bare one.
fn nth_suffix(mut n: usize) -> String {
    const ALPHABET: &[u8] = b"bcdefghijklmnopqrstuvwxyz"; // 25 letters, 'a' excluded
    let mut bytes = Vec::new();
    while n > 0 {
        let rem = (n - 1) % 25;
        bytes.push(ALPHABET[rem]);
        n = (n - 1) / 25;
    }
    bytes.reverse();
    String::from_utf8(bytes).expect("ascii only")
}

/// Why `key` can't be a citation key, or `None` when it can. Keys are cited in Typst as
/// `@key`, so they're limited to the characters Typst reads as part of one (ASCII letters,
/// digits, `_`, `-`, `.`), and can't end in `.` or `-`, which Typst reads as punctuation.
/// They're also filenames, so they can't start with `.` or `-` either.
pub fn key_problem(key: &str) -> Option<&'static str> {
    if key.is_empty() {
        return Some("A citation key can't be empty.");
    }
    if !key
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    {
        return Some("Use only letters (a–z), digits, and _ - . in a citation key.");
    }
    if key.starts_with(['.', '-']) || key.ends_with(['.', '-']) {
        return Some("A citation key can't start or end with . or -");
    }
    None
}

/// Assign a free key given the base and the set of already-taken keys. The first claimant
/// of a base keeps it bare; each later collision gets the next free `b`/`c`/… suffix.
pub fn assign_key(base: &str, existing: &HashSet<String>) -> String {
    if !existing.contains(base) {
        return base.to_string();
    }
    let mut n = 1;
    loop {
        let candidate = format!("{base}{}", nth_suffix(n));
        if !existing.contains(&candidate) {
            return candidate;
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn key_problems() {
        use super::key_problem;
        assert_eq!(key_problem("berdyaev1937destiny"), None);
        assert_eq!(key_problem("Smith_2020-faith.v2"), None);
        assert!(key_problem("").is_some());
        assert!(key_problem("smith 2020").is_some());
        assert!(key_problem("бердяев").is_some());
        assert!(key_problem("smith2020.").is_some());
        assert!(key_problem("-smith").is_some());
        assert!(key_problem("a/b").is_some());
    }

    #[test]
    fn non_latin_scripts_are_transliterated_not_dropped() {
        assert_eq!(ascii_fold("Бердяев"), "berdyaev");
        assert_eq!(ascii_fold("Καινή"), "kaine");
        assert_eq!(ascii_fold("Διαθήκη"), "diatheke");
        assert_eq!(ascii_fold("Щедрин"), "shchedrin");
        assert_eq!(ascii_fold("שלום"), "shlvm");
        assert_eq!(
            generate_base_key(Some("Бердяев"), Some(1937), Some("О назначении человека")).unwrap(),
            "berdyaev1937o"
        );
    }

    #[test]
    fn unfoldable_but_present_text_still_gets_a_key() {
        assert_eq!(
            generate_base_key(Some("東京"), Some(2001), Some("日本")).unwrap(),
            "entry2001"
        );
        assert!(generate_base_key(None, Some(2001), None).is_err());
    }

    use super::*;

    #[test]
    fn folds_diacritics() {
        assert_eq!(ascii_fold("Gutiérrez"), "gutierrez");
        assert_eq!(ascii_fold("Berdyaev"), "berdyaev");
        assert_eq!(ascii_fold("Þórð"), "thord");
        assert_eq!(ascii_fold("O'Brien"), "obrien");
        assert_eq!(ascii_fold("von Balthasar"), "vonbalthasar");
    }

    #[test]
    fn base_key_with_author_and_title() {
        let k =
            generate_base_key(Some("Berdyaev"), Some(1937), Some("The Destiny of Man")).unwrap();
        assert_eq!(k, "berdyaev1937destiny");
    }

    #[test]
    fn base_key_skips_leading_article() {
        let k = generate_base_key(
            Some("Cone"),
            Some(1970),
            Some("Black Theology and Black Power"),
        )
        .unwrap();
        assert_eq!(k, "cone1970black");
    }

    #[test]
    fn base_key_no_author_uses_title_word() {
        let k = generate_base_key(None, Some(1500), Some("The Cloud of Unknowing")).unwrap();
        assert_eq!(k, "cloud1500");
    }

    #[test]
    fn base_key_no_date() {
        let k = generate_base_key(Some("Anon"), None, Some("Fragment")).unwrap();
        assert_eq!(k, "anonnodatefragment");
    }

    #[test]
    fn unkeyable_without_author_or_title() {
        assert!(matches!(
            generate_base_key(None, Some(2020), None),
            Err(BibError::UnkeyableEntry)
        ));
    }

    #[test]
    fn collision_suffixes_are_stable_and_start_at_b() {
        let mut existing = HashSet::new();
        let base = "smith2020faith";

        let k1 = assign_key(base, &existing);
        assert_eq!(k1, "smith2020faith");
        existing.insert(k1);

        let k2 = assign_key(base, &existing);
        assert_eq!(k2, "smith2020faithb");
        existing.insert(k2);

        let k3 = assign_key(base, &existing);
        assert_eq!(k3, "smith2020faithc");
        existing.insert(k3);
    }

    #[test]
    fn node_slugs_are_folded_kebab() {
        assert_eq!(node_slug("Augustine of Hippo"), "augustine-of-hippo");
        assert_eq!(node_slug("Divine Simplicity"), "divine-simplicity");
        assert_eq!(node_slug("Gutiérrez"), "gutierrez");
        // Punctuation is dropped within a word, whitespace becomes a hyphen.
        assert_eq!(node_slug("  Pseudo-Dionysius  "), "pseudodionysius");
        // A label that folds to nothing falls back to "node".
        assert_eq!(node_slug("!!! ??? "), "node");
    }

    #[test]
    fn node_slug_collisions_reuse_assign_key() {
        let mut existing = HashSet::new();
        let base = node_slug("Origen");
        let s1 = assign_key(&base, &existing);
        assert_eq!(s1, "origen");
        existing.insert(s1);
        let s2 = assign_key(&base, &existing);
        assert_eq!(s2, "origenb");
    }

    #[test]
    fn suffix_rolls_over_past_z() {
        assert_eq!(nth_suffix(1), "b");
        assert_eq!(nth_suffix(25), "z");
        assert_eq!(nth_suffix(26), "bb");
    }

    #[test]
    fn search_fold_ignores_case_accents_and_punctuation_but_keeps_word_breaks() {
        assert_eq!(search_fold("Žižek, Slavoj"), "zizek slavoj");
        assert_eq!(search_fold("  The  Destiny-of Man! "), "the destiny of man");
        assert_eq!(search_fold("Gutiérrez"), "gutierrez");
        assert_eq!(search_fold(""), "");
        // Non-Latin scripts without a fold stay searchable as themselves.
        assert_eq!(search_fold("道德經 Daodejing"), "道德經 daodejing");
        // Cyrillic is transliterated the same way citation keys are.
        assert_eq!(search_fold("Бердяев"), ascii_fold("Бердяев"));
    }

    #[test]
    fn typed_words_match_in_any_order_and_by_prefix() {
        let hay = search_fold("Black Theology and Black Power Cone, James H. 1970 liberation");
        for q in [
            "black power",
            "power black",
            "cone 1970",
            "libera",
            "THEOLOGY",
            "",
            "  ",
        ] {
            assert!(matches_all_words(&hay, q), "{q:?} should match");
        }
        for q in ["black destiny", "cone 1971", "zizek"] {
            assert!(!matches_all_words(&hay, q), "{q:?} should not match");
        }
        assert!(matches_all_words(&search_fold("Žižek, Slavoj"), "zizek"));
        assert!(matches_all_words(
            &search_fold("Dostoevsky, Fyodor"),
            "dosto"
        ));
    }
}
