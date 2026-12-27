//! Progressive skill disclosure: metadata first, full instructions on demand.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillMetadata {
    pub name: String,
    pub summary: String,
    pub keywords: Vec<String>,
}

impl SkillMetadata {
    pub fn new(
        name: impl Into<String>,
        summary: impl Into<String>,
        keywords: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            name: name.into(),
            summary: summary.into(),
            keywords: keywords.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillRecord {
    pub metadata: SkillMetadata,
    pub instructions: String,
}

impl SkillRecord {
    pub fn new(metadata: SkillMetadata, instructions: impl Into<String>) -> Self {
        Self {
            metadata,
            instructions: instructions.into(),
        }
    }
}

/// Stores skills so only lightweight metadata enters the initial context.
#[derive(Debug, Default, Clone)]
pub struct SkillRegistry {
    order: Vec<String>,
    skills: HashMap<String, SkillRecord>,
    pub loaded_names: BTreeSet<String>,
}

impl SkillRegistry {
    pub fn new(skills: impl IntoIterator<Item = SkillRecord>) -> Self {
        let mut reg = Self::default();
        for skill in skills {
            reg.register(skill);
        }
        reg
    }

    pub fn register(&mut self, skill: SkillRecord) {
        let name = skill.metadata.name.clone();
        if !self.skills.contains_key(&name) {
            self.order.push(name.clone());
        }
        self.skills.insert(name, skill);
    }

    /// Return only metadata headers without loading full skill bodies.
    pub fn list_metadata(&self) -> Vec<&SkillMetadata> {
        self.order
            .iter()
            .filter_map(|name| self.skills.get(name).map(|r| &r.metadata))
            .collect()
    }

    /// Load full instructions only for skills whose keywords match `query`.
    pub fn match_and_load(&mut self, query: &str) -> Vec<&SkillRecord> {
        let query_lower = query.to_ascii_lowercase();
        let matched_names: Vec<String> = self
            .order
            .iter()
            .filter(|name| {
                self.skills.get(*name).is_some_and(|record| {
                    record
                        .metadata
                        .keywords
                        .iter()
                        .any(|kw| query_lower.contains(&kw.to_ascii_lowercase()))
                })
            })
            .cloned()
            .collect();

        for name in &matched_names {
            self.loaded_names.insert(name.clone());
        }

        matched_names
            .iter()
            .filter_map(|name| self.skills.get(name))
            .collect()
    }
}
