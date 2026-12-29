# Plans Index

Master registry for all action plans. Multiple plans may coexist (`active`, `in_progress`, `paused`, `done`, `archived`). Never delete completed or superseded plans—preserve them for audit and historical traceability.

## Registered Plans

| ID | Plan | Status | Progress | Blockers | Scope | Description |
| --- | --- | --- | --- | --- | --- | --- |
| `0001` | [CartoRidge Mirror Manager MVP](./0001-mirror-manager-mvp.md) | `done` | `33/33` | None | Full MVP | Phases 0–7: environment, SQLite, username+TOTP 2FA, `.zip` ingestion & signing, multi-mirror `/mirror`, public `/docs`, SolidJS UI, QA |
| `0002` | [Docker Distribution, Multi-Arch CI & Documentation Overhaul](./0002-docker-and-docs.md) | `done` | `14/14` | None | Docker, CI, Docs | Minimal Docker image, Nginx mirror cache sidecar, Compose examples (custom ports, TLS/no-TLS, volumes), native `amd64`/`arm64` GHCR workflows (no QEMU), expanded `docs/` |
| `0003` | [RN-Extended Generic Rebrand & Per-Mirror JSON Schema](./0003-rn-extended-generic-rebrand.md) | `pending` | `0/16` | None | Backend, UI, Rebrand, GHCR | Generic `react-native-extended` validation (`none` / `json-schema`), icon preview in UI, `APP_NAME` fix, visual refresh, full rebrand & repo/GHCR rename |

## Managing Multiple Plans

1. Assign the next sequential 4-digit ID (`0002`, `0003`, ...).
2. Create `agent_docs/plans/NNNN-<slug>.md` using the template below (English only).
3. Register the plan in the table above.
4. Keep **plan-local memory and decisions** inside each plan file; promote repository-wide rules to `agent_docs/memory/decisions.md`.
5. Track the primary active plan (and any parallel active plans) in `agent_docs/memory/state.md`.
6. Follow `agent_docs/planning_protocol.md` for step statuses, blockers, verifications, and audit logging.

---

## Plan Template

```markdown
# Plan NNNN — <Title>

- **ID**: `NNNN`
- **Status**: `pending` | `in_progress` | `blocked` | `awaiting_verification` | `done` | `archived`
- **Progress**: `0/X steps`
- **Last updated**: `YYYY-MM-DD`
- **Related ADRs**: `ADR-XXX`
- **Open questions / blockers**: None

## Objective
<Concise 2–4 line statement of scope and exit criteria.>

## Plan Memory
- **Key context & assumptions**: <Assumptions specific to this plan>
- **Constraints**: <Hard boundaries, compatibility contracts, non-goals>
- **Current handoff note**: <What the next session should know first>

## Plan Decisions
| ID | Date | Status | Decision | Rationale |
| --- | --- | --- | --- | --- |
| `PD-NNNN-01` | `YYYY-MM-DD` | `Accepted` | <Decision> | <Why> |

## Blockers & Pending Authorizations
| Ref | Type | Blocks | Status | Summary |
| --- | --- | --- | --- | --- |
| `Q-NNN` | `decision` / `authorization` | `NNNN/PX.Y` | `open` | <Question> |

## Pending Verifications
- [ ] <Verification item or manual/E2E sign-off required>

## Status Legend
`[ ]` `pending` · `[~]` `in_progress` · `[x]` `done` · `[!]` `blocked` · `[?]` `awaiting_verification` · `[-]` `skipped`

## Phase 0 — <Name>
- [ ] `P0.1`: <Atomic, verifiable step>
  - **Verification criteria**: <Concrete command or check>

## Change Audit Reference
See `agent_docs/memory/audit_log.md` filtered by plan ID `NNNN`.
```
