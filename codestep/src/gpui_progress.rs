//! Retain saved typing when the bundled GPUI course's examples change names.
use crate::{
    curriculum::{CourseBundle, DEFAULT_GPUI_COURSE_SLUG, stable_text_fingerprint},
    storage::CourseProgress,
};
use serde::Deserialize;
use std::sync::LazyLock;

const VERSION: u32 = 2;

#[derive(Deserialize)]
struct Replacement {
    bytes: usize,
    fingerprint: u64,
    #[serde(default)]
    whole: bool,
    text: String,
}

// Sorted longest-first so replacements do not accidentally cascade. Store
// fingerprints instead of carrying retired display strings into the new app.
static REPLACEMENTS: LazyLock<Vec<Replacement>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("migrations/gpui_v2_replacements.json"))
        .expect("valid GPUI example migration")
});

pub fn needs_upgrade(course: &CourseBundle, progress: &CourseProgress) -> bool {
    course.slug == DEFAULT_GPUI_COURSE_SLUG
        && course.version >= VERSION
        && progress.bundle_version.unwrap_or_default() < VERSION
}

pub fn migrate(course: &CourseBundle, progress: &CourseProgress) -> CourseProgress {
    let mut next = progress.clone();
    if !needs_upgrade(course, progress) {
        return next;
    }
    for buffer in next.typed_by_lesson.values_mut().chain(
        next.typed_files_by_lesson
            .values_mut()
            .flat_map(|files| files.values_mut()),
    ) {
        *buffer = substitute(buffer, &REPLACEMENTS);
    }
    // IDs and their order are stable; do not rewrite free-form challenges.
    next.bundle_version = Some(course.version);
    next
}

fn substitute(input: &str, replacements: &[Replacement]) -> String {
    let mut output = String::with_capacity(input.len());
    let mut at = 0;
    while at < input.len() {
        let rest = &input[at..];
        let found = replacements.iter().find(|entry| {
            entry.bytes > 0
                && rest.get(..entry.bytes).is_some_and(|old| {
                    let word = |ch: char| ch.is_alphanumeric() || ch == '_';
                    let bounded = !entry.whole
                        || (!input[..at].chars().next_back().is_some_and(word)
                            && !rest[entry.bytes..].chars().next().is_some_and(word));
                    bounded && stable_text_fingerprint(old.as_bytes()) == entry.fingerprint
                })
        });
        if let Some(found) = found {
            output.push_str(&found.text);
            at += found.bytes;
        } else {
            let ch = rest.chars().next().expect("nonempty remainder");
            output.push(ch);
            at += ch.len_utf8();
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacements_do_not_cascade_or_damage_unicode() {
        let pair = |old: &str, new: &str| Replacement {
            bytes: old.len(),
            fingerprint: stable_text_fingerprint(old.as_bytes()),
            whole: false,
            text: new.to_owned(),
        };
        let replacements = [
            pair("Old Dashboard", "New Dashboard"),
            pair("Old", "New"),
            pair("New", "Another"),
        ];
        assert_eq!(
            substitute("α Old Dashboard Old", &replacements),
            "α New Dashboard New"
        );
        let whole = [Replacement {
            whole: true,
            ..pair("Old", "New")
        }];
        assert_eq!(
            substitute("Old Older αOld Old_1", &whole),
            "New Older αOld Old_1"
        );
    }
}
