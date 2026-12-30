//! Portable progress. Locations are canonical application routes, never URLs.
use crate::{
    assessment::{Assessment, LESSON_MASK},
    roadmap::{CHECKS, PROJECTS},
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Backup {
    pub format: String,
    pub version: u32,
    pub completed_lessons: u64,
    pub bookmarks: u64,
    pub assessment: Assessment,
    pub project_checklists: u64,
    #[serde(deserialize_with = "serde::Deserialize::deserialize")]
    pub last_location: Option<String>,
}

pub const FORMAT: &str = "manipulator-lab-progress";
pub const VERSION: u32 = 1;

pub fn valid_location(route: &str) -> bool {
    for (prefix, range) in [
        ("learn", 0..LESSON_MASK.count_ones() as usize),
        ("project", 1..PROJECTS.len() + 1),
    ] {
        if let Some(id) = route.strip_prefix(prefix) {
            return id
                .parse::<usize>()
                .is_ok_and(|i| range.contains(&i) && i.to_string() == id);
        }
    }
    false
}

impl Backup {
    pub fn parse(raw: &str) -> Result<Self, &'static str> {
        let invalid = "Invalid progress file. Your progress is unchanged.";
        // Serde also accepts positional arrays for structs. Require named
        // JSON objects, then parse the original text to catch duplicate keys.
        let shape: serde_json::Value = serde_json::from_str(raw).map_err(|_| invalid)?;
        if !shape.get("assessment").is_some_and(|a| a.is_object()) {
            return Err(invalid);
        }
        drop(shape);
        let b: Self = serde_json::from_str(raw).map_err(|_| invalid)?;
        if b.format != FORMAT || b.version != VERSION {
            return Err("Incompatible backup format or version. Your progress is unchanged.");
        }
        if (b.completed_lessons | b.bookmarks) > LESSON_MASK
            || b.project_checklists >= 1 << (PROJECTS.len() * CHECKS)
            || b.last_location
                .as_deref()
                .is_some_and(|s| !valid_location(s))
            || !b.assessment.valid()
            || b.assessment.eligible(b.completed_lessons) == b.assessment.date.is_empty()
        {
            return Err(invalid);
        }
        Ok(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn legacy_submission_and_draft_keep_best() {
        let mut a = Assessment::decode("00000000000000000000|true|85|2024-02-29").unwrap();
        assert_eq!(a.attempts, [a.score()]);
        a.retake();
        a.choose(19, 2);
        let backup = Backup {
            format: FORMAT.into(),
            version: VERSION,
            completed_lessons: LESSON_MASK,
            bookmarks: 1 << 31,
            assessment: a.clone(),
            project_checklists: (1 << 36) - 1,
            last_location: Some("learn31".into()),
        };
        let raw = serde_json::to_string(&backup).unwrap();
        let restored = Backup::parse(&raw).unwrap();
        assert_eq!(restored.assessment, a);
        assert_eq!(a.best, Some(85));
        assert!(restored.assessment.eligible(restored.completed_lessons));
        for bad in [
            raw.replace("2024", "2023"),
            raw.replace("learn31", "learn32"),
            raw.replace("4294967295", "4294967294"),
            raw.replace("learn31", "project0"),
        ] {
            assert!(Backup::parse(&bad).is_err());
        }
    }

    #[test]
    fn required_fields_and_ranges() {
        let b = json!({"format":FORMAT,"version":VERSION,"completed_lessons":0,
            "bookmarks":0,"assessment":Assessment::default(),"project_checklists":0,"last_location":null});
        assert!(Backup::parse(&b.to_string()).is_ok());
        let mut positional = b.clone();
        positional["assessment"] = json!([vec![None::<u8>; 20], false, [], null, null, ""]);
        assert!(Backup::parse(&positional.to_string()).is_err());
        for field in b.as_object().unwrap().keys() {
            let mut bad = b.clone();
            bad.as_object_mut().unwrap().remove(field);
            assert!(Backup::parse(&bad.to_string()).is_err(), "{field}");
        }
        for field in b["assessment"].as_object().unwrap().keys() {
            let mut bad = b.clone();
            bad["assessment"].as_object_mut().unwrap().remove(field);
            assert!(Backup::parse(&bad.to_string()).is_err(), "{field}");
        }
        for route in [
            "learn-1",
            "project01",
            "learn+1",
            "lab0",
            "#learn1",
            "https://example.com",
        ] {
            assert!(!valid_location(route))
        }
    }
}
