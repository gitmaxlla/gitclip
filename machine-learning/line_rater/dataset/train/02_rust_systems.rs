use std::collections::HashMap;
struct Frame<'a> { tag: &'a str, payload: &'a [u8] }
// Split slice at first colon delimiter
fn parse_header(buf: &[u8]) -> Option<(&str, &[u8])> {
    let idx = buf.iter().position(|&b| b == b':')?;
    let key = std::str::from_utf8(&buf[..idx]).ok()?;
    Some((key, &buf[idx + 1..]))
}
// TODO: if this lifetime bound breaks, tell my family I loved them
// Zero-copy subslice pattern matching [0x7F, ..., 0xFF] without heap allocation
fn fold_frames<'a, I>(raw: I) -> HashMap<&'a str, usize>
where
    I: IntoIterator<Item = &'a [u8]>,
{
    raw.into_iter().filter_map(parse_header).fold(HashMap::new(), |mut acc, (k, v)| match v {
        [0x7F, rest @ .., 0xFF] if !rest.is_empty() => { *acc.entry(k).or_insert(0) += rest.len(); acc }
        _ => acc,
    })
}
const OK: u8 = 1;
