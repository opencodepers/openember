//! Matching and ordering for the library grid.

use crate::meta::{Filter, PresetInfo, Sort};

/// True when the preset passes every part of the filter.
///
/// The query is split into words. Each word must appear in the title, the
/// description or one of the tags, so `hot jet` finds a hot jet and not every
/// hot preset.
pub fn matches(preset: &PresetInfo, filter: &Filter) -> bool {
    if filter.size.is_some_and(|size| preset.resolution != size) {
        return false;
    }
    if filter
        .kind
        .is_some_and(|kind| !preset.tags.iter().any(|tag| tag == kind.tag()))
    {
        return false;
    }
    if filter
        .source
        .is_some_and(|source| preset.source() != source)
    {
        return false;
    }
    if !filter
        .tags
        .iter()
        .all(|wanted| preset.tags.iter().any(|tag| tag == wanted))
    {
        return false;
    }
    let haystack = format!(
        "{} {} {}",
        preset.title,
        preset.description,
        preset.tags.join(" ")
    )
    .to_lowercase();
    filter
        .query
        .split_whitespace()
        .all(|word| haystack.contains(&word.to_lowercase()))
}

/// Orders the list in place.
pub fn sort(list: &mut [PresetInfo], order: Sort) {
    match order {
        Sort::Name => list.sort_by_key(|preset| preset.title.to_lowercase()),
        Sort::Newest => list.sort_by(|a, b| {
            b.modified
                .cmp(&a.modified)
                .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        }),
        Sort::MostUsed => list.sort_by(|a, b| {
            b.uses
                .cmp(&a.uses)
                .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meta::PresetSource;

    fn preset(title: &str, description: &str, tags: &[&str], size: u32) -> PresetInfo {
        PresetInfo {
            folder: String::new(),
            id: title.to_lowercase(),
            title: title.to_string(),
            description: description.to_string(),
            tags: tags.iter().map(|tag| tag.to_string()).collect(),
            resolution: size,
            frames: 91,
            builtin: true,
            example: false,
            path: None,
            favourite: false,
            uses: 0,
            modified: 0,
        }
    }

    #[test]
    fn a_word_matches_the_title_the_description_and_a_tag() {
        let hot = preset("Jet Engine", "A hot exhaust", &["fire", "fast"], 128);
        let mut filter = Filter {
            query: "engine".to_string(),
            ..Filter::default()
        };
        assert!(matches(&hot, &filter));
        filter.query = "exhaust".to_string();
        assert!(matches(&hot, &filter));
        filter.query = "fast".to_string();
        assert!(matches(&hot, &filter));
        filter.query = "candle".to_string();
        assert!(!matches(&hot, &filter));
    }

    #[test]
    fn every_word_must_match() {
        let hot = preset("Jet Engine", "A hot exhaust", &["fire", "fast"], 128);
        let filter = Filter {
            query: "hot engine".to_string(),
            ..Filter::default()
        };
        assert!(matches(&hot, &filter));
        let filter = Filter {
            query: "hot candle".to_string(),
            ..Filter::default()
        };
        assert!(!matches(&hot, &filter));
    }

    #[test]
    fn a_tag_and_a_size_filter_combine() {
        let hot = preset("Jet Engine", "A hot exhaust", &["fire", "fast"], 128);
        let filter = Filter {
            tags: vec!["fire".to_string()],
            size: Some(128),
            ..Filter::default()
        };
        assert!(matches(&hot, &filter));
        let filter = Filter {
            tags: vec!["fire".to_string()],
            size: Some(64),
            ..Filter::default()
        };
        assert!(!matches(&hot, &filter));
        let filter = Filter {
            tags: vec!["fire".to_string(), "slow".to_string()],
            ..Filter::default()
        };
        assert!(!matches(&hot, &filter));
    }

    #[test]
    fn a_kind_filter_reads_the_tags() {
        let hot = preset("Jet Engine", "A hot exhaust", &["fire", "fast"], 128);
        let filter = Filter {
            kind: Some(crate::meta::Kind::Fire),
            ..Filter::default()
        };
        assert!(matches(&hot, &filter));
        let filter = Filter {
            kind: Some(crate::meta::Kind::Smoke),
            ..Filter::default()
        };
        assert!(!matches(&hot, &filter));
    }

    #[test]
    fn a_source_filter_tells_builtin_example_and_saved_apart() {
        let mut hot = preset("Jet Engine", "A hot exhaust", &["fire", "fast"], 128);
        hot.example = true;
        hot.builtin = false;
        let filter = Filter {
            source: Some(PresetSource::Example),
            ..Filter::default()
        };
        assert!(matches(&hot, &filter));
        let filter = Filter {
            source: Some(PresetSource::Builtin),
            ..Filter::default()
        };
        assert!(!matches(&hot, &filter));
        hot.example = false;
        let filter = Filter {
            source: Some(PresetSource::Saved),
            ..Filter::default()
        };
        assert!(matches(&hot, &filter));
    }
}
