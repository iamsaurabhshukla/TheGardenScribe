//! Merges the two recognizers. TinyASR gives word timestamps but no confidence score,
//! so this is a fixed, unmeasured heuristic, applied per pause-delimited phrase.
use tinyasr::Word;

const COMMON: &str = " a an and are as at be but by can do for from have he i if in is it me my not of on or \
please she so that the their them there they this to was we what when will with would you your ";

fn key(w: &Word) -> String {
    w.text.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase()
}

fn mid(w: &Word) -> f64 {
    (w.start as f64 + w.end as f64) / 2.0
}

/// Mostly English function words: keep the English phrase. Otherwise keep the Hindi phrase,
/// swapping in only English words that the user listed in vocabulary.txt.
pub fn fuse(english: Vec<Word>, hindi: Vec<Word>, vocabulary: &[String]) -> Vec<Word> {
    let mut all: Vec<(bool, Word)> = english.into_iter().map(|w| (true, w)).collect();
    all.extend(hindi.into_iter().map(|w| (false, w)));
    all.sort_by(|a, b| mid(&a.1).total_cmp(&mid(&b.1)));
    let mut phrases: Vec<Vec<(bool, Word)>> = Vec::new();
    let mut end = f64::MIN;
    for item in all {
        if phrases.is_empty() || item.1.start as f64 - end > 0.6 {
            phrases.push(Vec::new());
        }
        end = end.max(item.1.end as f64);
        phrases.last_mut().unwrap().push(item);
    }
    let mut out = Vec::new();
    for phrase in phrases {
        let (en, hi): (Vec<_>, Vec<_>) = phrase.into_iter().partition(|p| p.0);
        let common = en.iter().filter(|p| COMMON.contains(&format!(" {} ", key(&p.1)))).count();
        if hi.is_empty() || (!en.is_empty() && common * 10 >= en.len() * 3) {
            out.extend(en.into_iter().map(|p| p.1));
            continue;
        }
        let terms: Vec<Word> = en.into_iter().map(|p| p.1).filter(|w| vocabulary.contains(&key(w))).collect();
        let mut kept: Vec<Word> = hi
            .into_iter()
            .map(|p| p.1)
            .filter(|h| !terms.iter().any(|t| mid(h) >= t.start as f64 && mid(h) <= t.end as f64))
            .collect();
        kept.extend(terms);
        kept.sort_by(|a, b| mid(a).total_cmp(&mid(b)));
        out.extend(kept);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(items: &[(&str, u8)]) -> Vec<Word> {
        items.iter().map(|&(t, at)| Word { text: t.into(), start: at.into(), end: (at + 1).into(), join: false }).collect()
    }

    fn text(words: Vec<Word>) -> String {
        words.iter().map(|w| w.text.to_string()).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn english_phrase_wins() {
        let out = fuse(line(&[("open", 0), ("the", 1), ("door", 2)]), line(&[("ओपन", 0), ("द", 1), ("डोर", 2)]), &[]);
        assert_eq!(text(out), "open the door");
    }

    #[test]
    fn listed_term_replaces_overlapping_hindi_word_only() {
        let en = line(&[("kal", 0), ("meeting", 1), ("hey", 2)]);
        let hi = line(&[("कल", 0), ("मीटिंग", 1), ("है", 2)]);
        assert_eq!(text(fuse(en, hi, &["meeting".into()])), "कल meeting है");
    }

    #[test]
    fn one_language_missing_and_repeats_are_kept() {
        assert_eq!(text(fuse(line(&[]), line(&[("ना", 0), ("ना", 1)]), &[])), "ना ना");
        assert_eq!(text(fuse(line(&[("yes", 0)]), line(&[]), &[])), "yes");
    }
}
