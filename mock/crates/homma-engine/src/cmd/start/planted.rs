//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The words of the faults a rehearsal planted and of those the check named, and what is left of
//! the first once the second is taken out.

/// The faults planted that the check did not name, in the order they were planted, each once.
pub(crate) fn not_named<'a>(planted: &'a [String], named: &[String]) -> Vec<&'a str> {
    let mut left: Vec<&str> = Vec::new();
    for word in planted {
        if !named.contains(word) && !left.contains(&word.as_str()) {
            left.push(word);
        }
    }
    left
}

#[cfg(test)]
mod tests {
    use super::not_named;

    fn words(of: &[&str]) -> Vec<String> {
        of.iter().map(|w| (*w).to_string()).collect()
    }

    // Fails where the function names nothing, or names a planted fault that was named.
    #[test]
    fn a_planted_fault_the_check_did_not_name_is_what_planted_and_named_leaves() {
        let planted = words(&["drift:a", "stop:b", "report:c"]);
        let named = words(&["drift:a", "report:c"]);
        assert_eq!(not_named(&planted, &named), vec!["stop:b"]);
    }

    // Fails where a fault named but not planted is counted, or one planted and named is left.
    #[test]
    fn planted_and_named_leaves_nothing_where_every_planted_fault_is_named() {
        let planted = words(&["drift:a"]);
        let named = words(&["drift:a", "stop:other"]);
        assert!(not_named(&planted, &named).is_empty());
    }

    // Fails where a planted fault is judged by a prefix of its word and not by the whole word.
    #[test]
    fn a_fault_is_named_by_its_whole_word_and_not_by_a_row_that_shares_its_start() {
        let planted = words(&["stop:ab"]);
        let named = words(&["stop:a"]);
        assert_eq!(not_named(&planted, &named), vec!["stop:ab"]);
    }

    // Fails where nothing planted is read as nothing left, wrongly, or the empty case panics.
    #[test]
    fn nothing_planted_leaves_nothing() {
        assert!(not_named(&[], &words(&["drift:a"])).is_empty());
    }
}
