# agent-harness-rattle-lab

Anthropic 엔지니어링 20편 큐레이션 X 포스트를 바탕으로, 에이전트 하네스의 핵심 불변식(컨텍스트 토큰 예산, 병렬 워커 예산 보존, 안전 게이팅, 워크플로/루프 라우팅, 점진적 스킬 공개, MCP 코드 실행 절감)을 **Rattle 형식검증 파일럿(미컴파일 스텁)** 과 **실행 가능한 Python/pytest 레퍼런스**로 함께 정리한 저장소입니다.

> Reference Python implementation + uncompiled `anthropics/rattle` pilot covering AI agent harness invariants: context compaction, worker budget conservation, MCP token-savings estimation, progressive skill disclosure, workflow/loop routing, and monotonic risk gating.

## Source Attribution

- Source X post: `https://x.com/ggboy16888/status/2133962998616379883`
- Structured topic index: [`docs/ANTHROPIC_20_NOTES.md`](docs/ANTHROPIC_20_NOTES.md) (원문에서 잘린 `anthropic.com/research/...` 경로는 임의로 복원하지 않고 *truncated in source post*로 표시했습니다.)

## Rattle Pilot Disclaimer

- [`rattle/`](rattle/) 디렉터리의 `.rt` / `.antt` 파일은 `anthropics/rattle` 문법을 따른 **uncompiled experimental stub** 입니다.
- Rattle 컴파일러/증명기(소스 부트스트랩에 약 32 GiB RAM, 4–6시간 소요)가 본 실행 환경에 설치되어 있지 않으므로 **컴파일 및 기계적 증명 검증은 아직 수행되지 않았습니다.**

## Repository Layout

```text
.
├── docs/ANTHROPIC_20_NOTES.md   # 20개 주제 요약 인덱스 (URL 미조작)
├── rattle/
│   ├── README.md                # 미컴파일 실험 스텁 안내
│   ├── src/lib.rt               # #[total], #[never_panics], requires/ensures 커널
│   ├── specs/Lib.antt           # 이산 불변식 명세 스텁
│   └── proofs/Lib.antt          # AnTT 증명 스켈레톤
├── src/agent_harness/
│   ├── budget.py                # 토큰 예산 클램프·압축·워커 분배·MCP 절감 추정
│   ├── router.py                # 워크플로 vs 자율 루프 라우터 및 오케스트레이터/평가자
│   ├── safety.py                # ALLOW / CONFIRM / DENY 단조 위험 게이트
│   ├── skills.py                # 메타데이터 우선 점진적 스킬 로더
│   └── cli.py                   # 엔드투엔드 데모 CLI
├── tests/                       # pytest 단위 테스트
├── pyproject.toml
└── LICENSE                      # MIT
```

## Quickstart

```bash
pip install -e .
python3 -m agent_harness.cli
pytest
```

## Verification Status

- **Python / pytest:** 12 passed (`Python 3.11.2`, `pytest 9.2.0`).
- **Rattle / AnTT:** Uncompiled experimental stub (toolchain not installed in this environment).
