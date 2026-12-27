//! Permission gating and blast-radius classifier mirroring `rattle/src/lib.rt`.

use crate::HarnessError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum RiskLevel {
    Low = 0,
    Medium = 1,
    High = 2,
}

impl TryFrom<i32> for RiskLevel {
    type Error = HarnessError;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Low),
            1 => Ok(Self::Medium),
            2 => Ok(Self::High),
            _ => Err(HarnessError::InvalidInput(
                "risk_level must be 0 (LOW), 1 (MEDIUM), or 2 (HIGH).".into(),
            )),
        }
    }
}

impl FromStr for RiskLevel {
    type Err = HarnessError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "0" | "low" => Ok(Self::Low),
            "1" | "medium" | "med" => Ok(Self::Medium),
            "2" | "high" => Ok(Self::High),
            other => Err(HarnessError::InvalidInput(format!(
                "Invalid risk level '{other}'. Use low/0, medium/1, or high/2."
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
#[repr(u8)]
pub enum RiskDecision {
    Allow = 0,
    Confirm = 1,
    Deny = 2,
}

impl RiskDecision {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Allow => "ALLOW",
            Self::Confirm => "CONFIRM",
            Self::Deny => "DENY",
        }
    }
}

impl fmt::Display for RiskDecision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Monotonic decision rule: 0 = ALLOW, 1 = CONFIRM, 2 = DENY.
pub fn risk_gate(
    risk_level: i32,
    blast_radius: i64,
    max_auto_radius: i64,
) -> Result<RiskDecision, HarnessError> {
    let level = RiskLevel::try_from(risk_level)?;
    if blast_radius < 0 || max_auto_radius < 0 {
        return Err(HarnessError::InvalidInput(
            "blast_radius and max_auto_radius must be non-negative.".into(),
        ));
    }
    match level {
        RiskLevel::High => Ok(RiskDecision::Deny),
        RiskLevel::Medium => Ok(RiskDecision::Confirm),
        RiskLevel::Low if blast_radius > max_auto_radius => Ok(RiskDecision::Confirm),
        RiskLevel::Low => Ok(RiskDecision::Allow),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolAction {
    pub name: String,
    pub risk_level: RiskLevel,
    pub blast_radius: i64,
    #[serde(default)]
    pub reason: String,
}

impl ToolAction {
    pub fn new(name: impl Into<String>, risk_level: RiskLevel, blast_radius: i64) -> Self {
        Self {
            name: name.into(),
            risk_level,
            blast_radius,
            reason: String::new(),
        }
    }
}

/// Classify a sandboxed tool action against `max_auto_radius` (default 10 in Python).
pub fn classify_action(
    action: &ToolAction,
    max_auto_radius: i64,
) -> Result<RiskDecision, HarnessError> {
    risk_gate(action.risk_level as i32, action.blast_radius, max_auto_radius)
}
