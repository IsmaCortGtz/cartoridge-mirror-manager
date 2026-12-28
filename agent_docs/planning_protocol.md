# Multi-Plan, Memory, Decisions & Audit Protocol

Maintains deterministic continuity across sessions, agents, and parallel or sequential work plans. All entries across `agent_docs/` MUST be written in **English**.

## Directory Structure

- `agent_docs/plans/README.md` — Master index of all registered plans and the canonical plan template.
- `agent_docs/plans/NNNN-<slug>.md` — Self-contained action plan with phases, atomic steps, embedded **Plan Memory**, **Plan Decisions**, **Blockers & Authorizations**, **Pending Verifications**, and **Change Audit Reference**.
- `agent_docs/memory/state.md` — Compact cold-start snapshot pointing to active plan(s), current phase, blockers, and next actions.
- `agent_docs/memory/decisions.md` — Global Architectural Decision Records (`ADR-NNN`).
- `agent_docs/memory/open_questions.md` — Global open blockers/authorizations (`Q-NNN`) and resolved archive.
- `agent_docs/memory/worklog.md` — Chronological session and handoff narrative.
- `agent_docs/memory/audit_log.md` — Structured commit-level change and verification audit log.

## Multiple Plans Support

The repository supports multiple concurrent or sequential plans (for example, `0001-mirror-manager-mvp.md`, `0002-docker-deployment.md`, `0003-signing-key-rotation.md`).

- Each plan has a unique sequential 4-digit ID (`NNNN`), its own status, progress counter, **Plan Memory**, and **Plan Decisions**.
- Plan-local decisions (`PD-NNNN-01`, etc.) stay scoped inside that plan until they affect the whole repository; promote repository-wide rules to `ADR-NNN` in `agent_docs/memory/decisions.md`.
- Never delete completed or superseded plans—mark them `done` or `archived` to preserve traceability.
- `agent_docs/memory/state.md` tracks the primary active plan plus any secondary `in_progress` plans.

## Mandatory Session Cycle

### 1. Cold-Start
1. Read `agent_docs/memory/state.md`.
2. Open the active plan in `agent_docs/plans/`.
3. Check `agent_docs/memory/open_questions.md` and the plan's **Blockers & Pending Authorizations** table.
4. If the next step is linked to an `open` question or missing authorization, **stop and ask the user** before editing code.

### 2. Execution
1. Mark the step `[~]` (`in_progress`) in the active plan and reflect it in `state.md`. Keep at most 1–2 steps active at once.
2. Execute small, focused changes aligned strictly to the step.
3. Run the step's **Verification criteria**.
4. Commit the verified unit with a Conventional Commit (see `agent_docs/git_workflow.md`).
5. Append a row to `agent_docs/memory/audit_log.md` with date, plan/step, commit SHA, scope, summary, verification result, and authorization status.
6. Mark the step `[x]` (`done`)—or `[?]` (`awaiting_verification`) if manual/user verification is still required—and sync progress counters in both the plan file and `agent_docs/plans/README.md`.

### 3. Handling Blockers & Authorizations
1. Append `Q-NNN` to `agent_docs/memory/open_questions.md` with `Type` (`decision` or `authorization`), `Status: open`, `Plan / Blocks`, `Context`, `Options`, and `Recommendation`.
2. Mark the affected step(s) `[!]` (`blocked`) in the plan and list them in the plan's **Blockers & Pending Authorizations** table.
3. Update `state.md` and ask the user before proceeding past the blocker.
4. When resolved: move `Q-NNN` to **Resolved Questions** with date and answer, record an `ADR-NNN` or `PD-NNNN-NN` if binding, change affected steps from `[!]` to `[ ]`, and log the decision in `audit_log.md`.

### 4. Close / Handoff
1. Update the active plan's **Plan Memory** and progress counters.
2. Update `agent_docs/memory/state.md`.
3. Append a concise summary to `agent_docs/memory/worklog.md`.
4. Confirm `agent_docs/memory/audit_log.md` includes every commit made in the session.

## Standardized Step Statuses

| Mark | Status | Meaning |
| --- | --- | --- |
| `[ ]` | `pending` | Not started |
| `[~]` | `in_progress` | Currently executing |
| `[x]` | `done` | Completed and verified |
| `[!]` | `blocked` | Blocked by an open question, authorization, or external dependency |
| `[?]` | `awaiting_verification` | Implemented; waiting for manual, E2E, or user verification |
| `[-]` | `skipped` | Intentionally skipped (record reason inline) |

## Creating a New Plan

1. Copy the **Plan Template** from `agent_docs/plans/README.md` to `agent_docs/plans/NNNN-<slug>.md`.
2. Register the new plan in `agent_docs/plans/README.md`.
3. Add or switch the active plan pointer in `agent_docs/memory/state.md`.
4. Record the plan creation in `agent_docs/memory/audit_log.md`.
