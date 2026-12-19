"""Progressive skill disclosure: metadata first, full instructions on demand."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class SkillMetadata:
    name: str
    summary: str
    keywords: tuple[str, ...]


@dataclass(frozen=True)
class SkillRecord:
    metadata: SkillMetadata
    instructions: str


class SkillRegistry:
    """Stores skills so only lightweight metadata enters the initial context."""

    def __init__(self, skills: list[SkillRecord] | None = None) -> None:
        self._skills: dict[str, SkillRecord] = {}
        self.loaded_names: set[str] = set()
        for skill in skills or []:
            self.register(skill)

    def register(self, skill: SkillRecord) -> None:
        self._skills[skill.metadata.name] = skill

    def list_metadata(self) -> list[SkillMetadata]:
        """Return only metadata headers without loading full skill bodies."""
        return [record.metadata for record in self._skills.values()]

    def match_and_load(self, query: str) -> list[SkillRecord]:
        """Load full instructions only for skills whose keywords match query."""
        query_lower = query.lower()
        matched: list[SkillRecord] = []
        for record in self._skills.values():
            if any(kw.lower() in query_lower for kw in record.metadata.keywords):
                self.loaded_names.add(record.metadata.name)
                matched.append(record)
        return matched
