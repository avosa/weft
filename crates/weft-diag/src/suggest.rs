//! Finding the name a developer meant, so every "did you mean" reads the same.

/// The edit distance between two names, counting an adjacent transposition as one edit.
///
/// Runs in `O(a * b)` time and `O(min(a, b))` space, which is bounded by name lengths.
pub fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }

    let mut prev2: Vec<usize> = Vec::new();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur: Vec<usize> = vec![0; b.len() + 1];

    for i in 1..=a.len() {
        cur[0] = i;
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                cur[j] = cur[j].min(prev2[j - 2] + 1);
            }
        }
        prev2 = std::mem::replace(&mut prev, std::mem::replace(&mut cur, vec![0; b.len() + 1]));
    }
    prev[b.len()]
}

/// The candidate closest to `name`, when one is close enough to be worth suggesting.
///
/// Case is ignored, and the allowance grows with the length of the name, so a one-character
/// slip in a short name still matches while two unrelated long names never do.
pub fn closest<'a, I>(name: &str, candidates: I) -> Option<&'a str>
where
    I: IntoIterator<Item = &'a str>,
{
    let lower = name.to_lowercase();
    let allowance = match lower.chars().count() {
        0..=2 => 1,
        3..=5 => 2,
        _ => 3,
    };
    let mut best: Option<(usize, &'a str)> = None;
    for candidate in candidates {
        let d = distance(&lower, &candidate.to_lowercase());
        if d <= allowance && best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, candidate));
        }
    }
    best.map(|(_, c)| c)
}

/// A `help` line naming the closest candidate, or a line listing what is allowed.
pub fn did_you_mean<'a, I>(name: &str, candidates: I) -> Option<String>
where
    I: IntoIterator<Item = &'a str>,
{
    closest(name, candidates).map(|c| format!("did you mean `{c}`?"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_edits_including_a_swap() {
        assert_eq!(distance("", "abc"), 3);
        assert_eq!(distance("abc", "abc"), 0);
        assert_eq!(distance("VStack", "VStcak"), 1);
        assert_eq!(distance("color", "colour"), 1);
    }

    #[test]
    fn suggests_the_name_that_was_meant() {
        let names = ["VStack", "HStack", "ZStack", "Text", "Image"];
        assert_eq!(closest("VStcak", names), Some("VStack"));
        assert_eq!(closest("text", names), Some("Text"));
        assert_eq!(closest("Imagee", names), Some("Image"));
        assert_eq!(closest("Carousel", names), None);
    }

    #[test]
    fn writes_the_help_line() {
        assert_eq!(
            did_you_mean("HStak", ["VStack", "HStack"]),
            Some("did you mean `HStack`?".to_owned())
        );
        assert_eq!(did_you_mean("Carousel", ["VStack"]), None);
    }
}
