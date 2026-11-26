use serde::Deserialize;
use std::collections::HashMap;

const GH_LANGS_FB: &str = include_str!("../fallback/github-langs.yml");
const SHIKI_LANGS_FB: &str = include_str!("../fallback/shiki-langs.js");

#[derive(Debug, Deserialize)]
struct LinguistPartialEntry {
    #[serde(rename = "type")]
    entity_type: String,
    tm_scope: String,
    extensions: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct ShikiPartialEntry {
    #[serde(rename = "scopeName")]
    tm_scope: String,
    #[serde(rename = "displayName")]
    display_name: String,
    name: String,
}

#[derive(Debug, Eq, PartialEq, Hash, Clone)]
pub struct Language {
    pub tm_scope: String,
    pub display_name: String,
    pub client_name: String,
}

// TODO: Would be nice to have a task autorun regularly
// to update language lists and all that
fn build_ext_to_tm_scope() -> HashMap<String, String> {
    let contents = &GH_LANGS_FB;

    let part_ling_data: HashMap<String, LinguistPartialEntry> =
        serde_saphyr::from_str(contents).unwrap();

    let part_ling_data_prog_lang: HashMap<String, LinguistPartialEntry> = part_ling_data
        .into_iter()
        .filter(|(_, entry)| entry.entity_type == "programming")
        .collect();

    let mut ext_to_lang: HashMap<String, String> = HashMap::new();

    for (_, part_entry) in part_ling_data_prog_lang {
        if let Some(lang_exts) = part_entry.extensions {
            for extension in lang_exts {
                ext_to_lang.insert(extension, part_entry.tm_scope.clone());
            }
        }
    }

    ext_to_lang
}

fn build_supported_client_langs() -> HashMap<String, Language> {
    let contents = &SHIKI_LANGS_FB;

    let (_, arr_with_suffix) = contents.split_once("[").unwrap();
    let (arr_json5_str_malformed, _) = arr_with_suffix.split_once("export const").unwrap();

    let arr_json5_str = format!("[{}", arr_json5_str_malformed);

    let supported_langs_shiki: Vec<ShikiPartialEntry> = json5::from_str(&arr_json5_str).unwrap();

    supported_langs_shiki
        .into_iter()
        .map(|shiki_p_entry| {
            (
                shiki_p_entry.tm_scope.clone(),
                Language {
                    tm_scope: shiki_p_entry.tm_scope.clone(),
                    display_name: shiki_p_entry.display_name,
                    client_name: shiki_p_entry.name,
                },
            )
        })
        .collect()
}

pub fn build_ext_to_lang() -> HashMap<String, Language> {
    let langs_by_ext = build_ext_to_tm_scope();
    let supported_langs = build_supported_client_langs();

    langs_by_ext
        .into_iter()
        .filter_map(|(ext, tm_scope)| {
            supported_langs
                .get(&tm_scope)
                .map(|lang| (ext, lang.clone()))
        })
        .collect()
}
