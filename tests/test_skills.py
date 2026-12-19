from agent_harness.skills import SkillMetadata, SkillRecord, SkillRegistry


def test_progressive_skill_disclosure():
    reg = SkillRegistry(
        [
            SkillRecord(SkillMetadata("alpha", "Alpha skill", ("alpha", "token")), "Full alpha body"),
            SkillRecord(SkillMetadata("beta", "Beta skill", ("beta", "sql")), "Full beta body"),
        ]
    )
    assert len(reg.list_metadata()) == 2
    assert reg.loaded_names == set()

    matched = reg.match_and_load("need help with token budget")
    assert [m.metadata.name for m in matched] == ["alpha"]
    assert reg.loaded_names == {"alpha"}
