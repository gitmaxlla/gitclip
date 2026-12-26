// AI-generated port of machine-learning/line_rater
// feature extraction code

use std::collections::{HashMap, HashSet};

// Feature order MUST match your coefficient vector:
pub struct Features {
    pub nonspace_top_char_inter_ratio: f64,
    pub nonspace_top_char_outer_ratio: f64,
    pub non_alphanum_chars_ratio: f64,
    pub unique_non_alphanum_chars_capped_norm: f64,
    pub average_fuzz_similarity_n2: f64,
    pub average_fuzz_similarity_n5: f64,
    pub len_capped_norm: f64,
    pub len_capped_norm_uniqueness: f64,
    pub whitespace_ratio: f64,
    pub first_nonwhitespace_repeats_capped: f64,
}

pub struct LinearModel {
    pub coefs: [f64; 10],
    pub bias: f64,
}

impl LinearModel {
    pub fn score(&self, f: &Features) -> f64 {
        let v = [
            f.nonspace_top_char_inter_ratio,
            f.nonspace_top_char_outer_ratio,
            f.non_alphanum_chars_ratio,
            f.unique_non_alphanum_chars_capped_norm,
            f.average_fuzz_similarity_n2,
            f.average_fuzz_similarity_n5,
            f.len_capped_norm,
            f.len_capped_norm_uniqueness,
            f.whitespace_ratio,
            f.first_nonwhitespace_repeats_capped,
        ];
        let mut s = self.bias;
        for i in 0..10 {
            s += self.coefs[i] * v[i];
        }
        s
    }
}

fn chars_len(s: &str) -> usize {
    s.chars().count()
}

// First-encountered winner on ties (matches Counter.most_common insertion order).
fn top_char_of(s: &str) -> Option<(char, f64)> {
    let mut order: Vec<(char, u32)> = Vec::new();
    let mut index: HashMap<char, usize> = HashMap::new();
    let mut total = 0usize;
    for ch in s.chars() {
        if ch.is_whitespace() {
            continue;
        }
        total += 1;
        match index.get(&ch) {
            Some(&i) => order[i].1 += 1,
            None => {
                index.insert(ch, order.len());
                order.push((ch, 1));
            }
        }
    }
    if total == 0 {
        return None;
    }
    let mut best: Option<(char, u32)> = None;
    for &(c, cnt) in &order {
        match best {
            Some((_, bc)) if cnt > bc => best = Some((c, cnt)),
            None => best = Some((c, cnt)),
            _ => {}
        }
    }
    let (c, cnt) = best.unwrap();
    Some((c, cnt as f64 / total as f64))
}

// '$' padding of N-1 on each side; multiset of N-char windows.
fn gram_bag<const N: usize>(s: &str) -> HashMap<[char; N], u32> {
    let pad = N - 1;
    let mut chars: Vec<char> = Vec::with_capacity(chars_len(s) + 2 * pad);
    chars.extend(std::iter::repeat('$').take(pad));
    chars.extend(s.chars());
    chars.extend(std::iter::repeat('$').take(pad));

    let mut bag: HashMap<[char; N], u32> = HashMap::new();
    if chars.len() >= N {
        for w in chars.windows(N) {
            let mut key = ['\0'; N];
            key.copy_from_slice(w);
            *bag.entry(key).or_insert(0) += 1;
        }
    }
    bag
}

fn jaccard<const N: usize>(
    a: &HashMap<[char; N], u32>,
    b: &HashMap<[char; N], u32>,
    a_total: u32,
    b_total: u32,
) -> f64 {
    let shared: u32 = a
        .iter()
        .map(|(k, &va)| va.min(*b.get(k).unwrap_or(&0)))
        .sum();
    let denom = a_total + b_total - shared;
    if denom == 0 {
        0.0
    } else {
        f64::from(shared) / f64::from(denom)
    }
}

pub fn extract_features(lines: &[&str]) -> Vec<Features> {
    let n = lines.len();
    if n == 0 {
        return Vec::new();
    }

    let top: Vec<Option<(char, f64)>> = lines.iter().map(|l| top_char_of(l)).collect();

    let avg_line_len_capped: f64 = lines
        .iter()
        .map(|l| (chars_len(l) as f64).min(150.0))
        .sum::<f64>()
        / n as f64;

    let bags2: Vec<_> = lines.iter().map(|l| gram_bag::<2>(l)).collect();
    let bags5: Vec<_> = lines.iter().map(|l| gram_bag::<5>(l)).collect();
    let total2: Vec<u32> = lines.iter().map(|l| chars_len(l) as u32 + 1).collect(); // L + N - 1
    let total5: Vec<u32> = lines.iter().map(|l| chars_len(l) as u32 + 4).collect();

    let mut out = Vec::with_capacity(n);

    for i in 0..n {
        let curr = lines[i];
        let clen = chars_len(curr);

        let len_capped = (clen as f64).min(150.0);
        let len_capped_norm = len_capped / 150.0;

        let mut unique_set: HashSet<char> = HashSet::new();
        for ch in curr.chars() {
            if !ch.is_alphanumeric() {
                unique_set.insert(ch);
            }
        }
        let unique_non_alphanum_chars_capped_norm = unique_set.len().min(10) as f64 / 10.0;

        let nonspace_top_char_inter_ratio = top[i].map(|t| t.1).unwrap_or(0.0);

        let mut whitespace_ratio = 0.0;
        let mut non_alphanum_chars_ratio = 0.0;
        let mut first_nonwhitespace_repeats_capped = 0.0;

        if clen > 0 {
            let tokens = curr.split_whitespace().count();
            whitespace_ratio = tokens.saturating_sub(1) as f64 / clen as f64;

            let nalnum = curr.chars().filter(|c| !c.is_alphanumeric()).count();
            non_alphanum_chars_ratio = nalnum as f64 / clen as f64;

            let lstripped = curr.trim_start();
            if let Some(first) = lstripped.chars().next() {
                let repeats = lstripped.chars().skip(1).filter(|&c| c == first).count();
                first_nonwhitespace_repeats_capped = repeats.min(7) as f64 / 7.0;
            }
        }

        let mut sum2 = 0.0;
        let mut sum5 = 0.0;
        let mut top_char_matches = 0usize;

        for j in 0..n {
            if i == j {
                continue;
            }
            if let (Some(a), Some(b)) = (top[i], top[j]) {
                if a.0 == b.0 {
                    top_char_matches += 1;
                }
            }
            sum2 += jaccard(&bags2[i], &bags2[j], total2[i], total2[j]);
            sum5 += jaccard(&bags5[i], &bags5[j], total5[i], total5[j]);
        }

        let average_fuzz_similarity_n2 = sum2 / n as f64;
        let average_fuzz_similarity_n5 = sum5 / n as f64;
        let nonspace_top_char_outer_ratio = top_char_matches as f64 / n as f64;

        let len_slack_l = avg_line_len_capped.max(0.01);
        let len_slack_r = 150.0 - avg_line_len_capped;
        let len_capped_norm_uniqueness = if len_capped > avg_line_len_capped {
            len_capped / len_slack_r
        } else {
            len_capped / len_slack_l
        };

        out.push(Features {
            nonspace_top_char_inter_ratio,
            nonspace_top_char_outer_ratio,
            non_alphanum_chars_ratio,
            unique_non_alphanum_chars_capped_norm,
            average_fuzz_similarity_n2,
            average_fuzz_similarity_n5,
            len_capped_norm,
            len_capped_norm_uniqueness,
            whitespace_ratio,
            first_nonwhitespace_repeats_capped,
        });
    }

    out
}

// Half-open [start, end): best-sum window of `window` lines; strict '>' → earliest on ties.
fn best_window(scores: &[f64], window: usize) -> (usize, usize) {
    let l = scores.len();
    if l == 0 {
        return (0, 0);
    }
    if window == 0 || window >= l {
        return (0, l);
    }
    let mut sum: f64 = scores[..window].iter().sum();
    let mut best = sum;
    let mut best_start = 0usize;
    for i in 1..=l - window {
        sum += scores[i + window - 1] - scores[i - 1];
        if sum > best {
            best = sum;
            best_start = i;
        }
    }
    (best_start, best_start + window)
}

/// Split text into lines, score each, pick the best window, and slice the
/// original text back out by byte offset (preserves line endings exactly).
pub fn guess_chunk<'a>(text: &'a str, model: &LinearModel, window: usize) -> &'a str {
    let raw: Vec<&str> = text.split_inclusive('\n').collect();
    if raw.is_empty() {
        return "";
    }

    // Strip trailing newline chars for feature extraction.
    // Match this trimming to how your Python builds `ctx.lines`.
    let contents: Vec<&str> = raw
        .iter()
        .map(|l| l.trim_end_matches(['\r', '\n']))
        .collect();

    let feats = extract_features(&contents);
    let scores: Vec<f64> = feats.iter().map(|f| model.score(f)).collect();
    let (start, end) = best_window(&scores, window);

    // Prefix byte offsets so the selected range maps back to a contiguous &str.
    let mut offsets = Vec::with_capacity(raw.len() + 1);
    let mut off = 0;
    for l in &raw {
        offsets.push(off);
        off += l.len();
    }
    offsets.push(off);

    &text[offsets[start]..offsets[end]]
}
