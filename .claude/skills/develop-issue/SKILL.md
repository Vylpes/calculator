---
name: develop-issue
description: >-
  Implements an approved Forgejo issue through the development cycle (step/todo →
  step/doing → step/review → step/testing → step/uat): branches from main
  (trunk-based) into short-lived feature/*, codes against acceptance criteria, opens a WIP PR, assigns the
  issue to the user, and advances one step/* label per run. Use when the user points at a bug/defect/dependencies/story/change
  ticket, asks to develop/implement an issue, or run the development runner manually.
---

# Develop Issue

Manual counterpart to the **Forgejo development runner**. Work **one** user-specified implementable issue through `step/*`. **Do not merge PRs.**

Unlike `plan-issue` / `triage-issue`, this skill **implements**: it moves labels and opens the PR as it goes. Stop and ask only when blocked or at human-owned steps (`step/review`, `step/uat`).

## One step per run

Each run does the work for the issue's **current** `step/*` row in the development ladder, makes **at most one** `step/*` transition, then **stops** and reports. Do not carry on into the next row in the same run, even if it looks quick. The user starts another run for the next step.

## Inputs

Forgejo issue reference in any of:

- URL: `https://git.vylpes.xyz/External/card-drop/issues/528`
- `owner/repo#n`: `External/card-drop#528`
- Number only: `528` — resolve from `git remote get-url origin`

## In scope

Only when there is **no** `needs/*` label and the issue has one of:

| Label | Behaviour |
|-------|-----------|
| `type/bug` | Debug and fix |
| `type/defect` | Fix fallen-out-of-QA work from a parent story/change |
| `type/dependencies` | Dependency upgrades / resolution fixes |
| `type/story` | Implement the story |
| `type/change` | Implement the change |

**Skip / redirect:**

- Any `needs/*` → use `plan-issue`
- `type/idea` / `type/epic` / `type/investigation` / `type/spike` / `type/alert` / `type/incident` → use `triage-issue`
- `type/admin` → ignore (time logging)
- `blocked` with unanswered blockers → stop until the human clears it (or answers in chat/comments)
- `step/uat` → **stop**; human owns UAT (close or comment + move back to `step/todo`)

If there is no `step/*` but the type is in scope and planning is done (no `needs/*`), treat as **`step/todo`** and add that label when picking up.

## Development ladder

Only one `step/*` label at a time (`exclusive`).

| Current | This run's work | On success (then stop) | If stuck |
|---------|-----------------|------------------------|----------|
| `step/todo` (or none) | Pick up: assign, move to `step/doing` straight away, branch, implement, verify, open a **draft** PR | Ends at `step/doing` | Comment, add `blocked`, **stop** |
| `step/doing` | Finish the implementation on the existing branch, verify, self-check, mark the PR **ready** (undraft). **Never approve your own PR.** | → `step/review` | Comment, add `blocked`, **stop** |
| `step/review` | Human-owned. Only push fixes for review feedback the human asks for; no label change | — (human moves to `step/testing`) | — |
| `step/testing` | Run project checks + the issue's test plan vs criteria | Pass → `step/uat`; fail → `step/todo` + failure notes comment | — |
| `step/uat` | **Stop.** Leave for human | — | Human closes or sends back to `step/todo` |

For `step/todo`, the `step/doing` label goes on at pickup so the ticket shows work is in progress. Finishing the implementation does **not** also move it to `step/review`; that is the next run.

## Status updates (always)

Keep the ticket's Forgejo status current **as you go**. These updates do not wait for chat approval:

- **Assign on pickup:** once Step 2 confirms the issue is in scope, call `get_authenticated_user` and take its `login`. Then call `edit_issue` with `assignees` set to the existing assignees plus that login. Do not drop anyone already assigned.
- **Move `step/*` when the work moves.** Apply each transition in the Step 6 table when it happens, not all at once at the end. Add or remove `blocked` the same way.
- **How to change labels:** Don't call `remove_issue_label`: it returns 422 `label does not exist` for org-level labels.
  - **`step/*` (exclusive):** move it by calling `add_issue_labels` with the new label only. Forgejo removes the old `step/*` automatically.
  - **`blocked` (non-exclusive):** remove it with `replace_issue_labels`, passing the full list of label ids to keep (the current ids from `get_issue.labels` minus `blocked`). Keep `type/*` and every unrelated label.
- **RabbitLabs org label ids.** Listing org labels returns 403 and the `labels` filter is ignored; verify an id with `get_org_label` if needed:
  - `step/todo` 311, `step/doing` 312, `step/review` 315, `step/testing` 313, `step/uat` 314
  - `blocked` 221, `question` 224

## Workflow

```
Task Progress:
- [ ] Step 1: Resolve issue reference
- [ ] Step 2: Fetch issue + confirm developable; note the current step/*; assign to user (step/todo → step/doing)
- [ ] Step 3: Create/use short-lived feature/* branch from main
- [ ] Step 4: Implement (criteria + codebase)
- [ ] Step 5: Verify (lint/test/build as appropriate)
- [ ] Step 6: Open or update PR; make this run's one step/* transition
- [ ] Step 7: Stop and report back
```

Only do the steps the current row of the ladder needs. A `step/testing` run, for example, skips Steps 3–4, and a `step/review` or `step/uat` run stops after Step 2.

### Step 1: Resolve issue reference

Extract `owner`, `repo`, `index`. From remote if needed:

```bash
git remote get-url origin
# ssh://git@host:port/Owner/repo.git → owner=Owner, repo=repo
```

### Step 2: Fetch issue + confirm

Use **user-forgejo**:

1. `get_issue` — title, body, labels, milestone, assignees
2. `list_issue_comments` — test plans, prior failure notes, Q&A
3. Fetch linked parents (`Epic: #543`, `Parent: #531`) when they constrain scope
4. Find an existing PR for this issue (`list_pull_requests` / search title `#{index}` / `feature/{index}-*`)

Redirect if out of scope (see above). If criteria are missing or the work is unclear after reading body + comments: assign to the user, comment, add `blocked`, **stop** — do not invent scope.

Once it is in scope, apply the pickup status update **before branching**. Assign the issue to the authenticated user. If the issue is at `step/todo` (or has no `step/*`), move it to `step/doing`. If it is already at `step/doing`, `step/review` or `step/testing`, keep that label.

### Step 3: Branching

The repo uses **trunk-based development**: `main` is the trunk and the only long-lived branch. There are no `release/*` or `hotfix/*` branches; every change (features, bug fixes, urgent fixes) branches from and merges back into `main`. Releases are cut from `main` (e.g. tags), not from release branches.

| Situation | Base | Working branch |
|-----------|------|----------------|
| Any work (story, change, bug, defect, dependencies, urgent fix) | `main` | `feature/{index}-{short-slug}` |
| Human branch already exists for the issue | Use that branch; do not rename | — |

```bash
git fetch origin
git checkout -B feature/{index}-{short-slug} origin/main
```

- The issue milestone does **not** pick a base branch; it is only for tracking.
- Keep branches **short-lived** and small: one issue per branch, no unrelated tickets. If a ticket is large, ask whether to split it rather than holding a long-running branch.
- Keep the branch current with `main` (`git fetch origin && git rebase origin/main`) before pushing / marking ready; resolve conflicts on the working branch.
- Push with `-u` when opening/updating the PR. `--force-with-lease` is fine on your own `feature/*` branch after a rebase.
- Never commit or push directly to `main`; changes land via PR only.

### Step 4: Implement

1. Confirm the issue is now at `step/doing` and assigned to the user (Step 2).
2. Implement against acceptance criteria / reported vs expected behaviour.
3. Follow existing repo patterns (Rust modules under `src/`, integration tests in `tests/`, README when user-facing behaviour changes).
4. Keep scope tight — no drive-by refactors.
5. Commit when the user asks, or when needed to push a WIP PR; follow repo commit style. Never push to `main` directly or force-push it.

### Step 5: Verify

Run what the change warrants (typically):

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build
```

CI (`.forgejo/workflows/test.yml`) runs `cargo build` and `cargo test` on `feature/*` pushes, so those two must pass. Fix `fmt`/`clippy` issues in code you touched; don't reformat unrelated files.

For `step/testing`, also walk the issue’s QA test-plan comment (from planning) and note pass/fail in an issue comment.

### Step 6: PR + labels

**PR**

- Head: `feature/{index}-{short-slug}` → base: `main`
- Title: concise; include `(#{index})`
- Body: use `.forgejo/PULL_REQUEST_TEMPLATE.md` if it exists; link the issue as a plain reference (e.g. `Ticket: #{index}`); summarize changes + how tested
- **Never use closing keywords** (`Fixes`, `Closes`, `Resolves` and their variants) for the issue in the PR title, body or commit messages. The issue must stay open after merge so it can go through `step/testing` and `step/uat`. The human closes it after UAT.
- **Do not set a milestone on the PR** (omit `milestone` in `create_pull_request` / `edit_pull_request`). Only the issue is milestoned.
- Open as **draft / WIP** in the `step/todo` run; it stays draft while the issue is at `step/doing`
- In the `step/doing` run, when moving to `step/review`: mark the PR **ready** (undraft). Self-review in chat/PR description; **do not** submit an Approve review on your own PR
- `create_pull_request` / `edit_pull_request` via **user-forgejo**; do not merge

**Labels** (`step/*` exclusive; apply as described in Status updates: `add_issue_labels` for the new `step/*`, `replace_issue_labels` to remove `blocked`):

Each run makes only the one transition for its starting label:

| Run starts at | Transition | Mutate |
|---------------|------------|--------|
| `step/todo` / none | pickup | assign to authenticated user; add `step/doing`; remove `blocked` if unblocking |
| `step/doing` | ready for human | add `step/review` |
| `step/testing` | test pass | add `step/uat` |
| `step/testing` | test fail | add `step/todo`; comment failure notes |
| any | unclear work | keep or set `step/todo` / `step/doing` as appropriate; add `blocked`; comment |

Label ids: see Status updates.

Do not change `type/*`, milestone, or title unless asked. The only assignee change is adding the user. Do not remove `needs/approval` (planning owns that; develop issues should not have `needs/*`).

### Step 7: Report back

- Issue URL + current `step/*` + assignee
- Branch name + PR URL
- What was implemented / verified
- What the human must do next (approve PR, move `step/review` → `step/testing`, UAT, or answer a blocker)

## MCP tools

| Action | Tool |
|--------|------|
| Fetch issue | `get_issue`, `list_issue_comments` |
| Comment | `create_issue_comment` |
| Labels | `add_issue_labels`, `replace_issue_labels` (not `remove_issue_label`) |
| Assign | `get_authenticated_user`, `edit_issue` (`assignees`) |
| PRs | `create_pull_request`, `edit_pull_request`, `get_pull_request`, `list_pull_requests` |

Read MCP tool schemas before calling. Git for branch/commit/push; Forgejo MCP for issue/PR metadata.

## Additional resources

- Examples: [examples.md](examples.md)
- PR template: `.forgejo/PULL_REQUEST_TEMPLATE.md`
- Test plans: `docs/test-plans/`
- Planning: `.claude/skills/plan-issue/SKILL.md`
- Triage: `.claude/skills/triage-issue/SKILL.md`
- Human PR review (not your own Approve): `.claude/skills/review-pr/SKILL.md`
