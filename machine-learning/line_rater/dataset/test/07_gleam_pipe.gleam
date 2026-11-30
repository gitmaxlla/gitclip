import gleam/int
import gleam/list
import gleam/string

pub type SlugOptions {
  SlugOptions(max_len: Int, separator: String, lowercase: Bool)
}

pub fn default_options() -> SlugOptions {
  SlugOptions(max_len: 64, separator: "-", lowercase: True)
}

pub fn get_max_len(opts: SlugOptions) -> Int {
  opts.max_len
}

pub fn normalize_slug(raw: String) -> String {
  raw
  |> string.trim()
  |> string.lowercase()
  |> string.split(" ")
  |> list.filter(fn(part) { part != "" })
  |> string.join("-")
}

pub fn truncate_slug(slug: String, max_len: Int) -> String {
  case max_len <= 0 {
    True -> ""
    False ->
      slug
      |> string.slice(0, max_len)
      |> string.trim_end()
  }
}

pub fn format_indexed(base: String, idx: Int) -> String {
  base <> "-" <> int.to_string(idx)
}
