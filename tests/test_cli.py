from agent_harness.cli import build_demo_report, main


def test_cli_demo_report(capsys):
    report = build_demo_report()
    assert report["compaction"]["used_tokens"] <= 1000
    assert "system-safety-policy" in report["compaction"]["kept"]
    assert report["mcp_savings"]["tokens_saved"] > 0
    assert report["harness"]["passed"] is True
    assert report["safety_decisions"]["delete_prod"] == "DENY"

    assert main() == 0
    captured = capsys.readouterr()
    assert "mcp_savings" in captured.out
