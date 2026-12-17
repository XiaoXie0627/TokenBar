# Issue tracker: GitHub

[TokenBar Issues](https://github.com/XiaoXie0627/TokenBar/issues) is the source of truth for specs and tickets. Use `gh` with `-R XiaoXie0627/TokenBar` even in linked worktrees. The `upstream` remote belongs to a different project.

**PRs as a request surface: no.** Triage issues only. GitHub shares numbers between issues and PRs; check the link before changing a ticket.

## Read and publish

1. Before the first write, verify `gh repo view XiaoXie0627/TokenBar --json nameWithOwner,hasIssuesEnabled`. Stop if the target differs or Issues is disabled. Only publish or change remote content when authorized.
2. Search open and closed issues before creating a ticket: `gh issue list -R XiaoXie0627/TokenBar --state all --search 'keywords in:title'`. Read the full context with `gh issue view <n> -R XiaoXie0627/TokenBar --json number,title,body,state,labels,comments,url`.
3. To publish, use `gh issue create -R XiaoXie0627/TokenBar --title '…' --label <type> --label <role> --body-file -` with the body on stdin. Describe the user-visible problem, scope, and observable acceptance criteria. List unknowns as questions rather than invented requirements. Use the [triage rules](triage-labels.md) to choose the role.
4. To change a role, use `gh issue edit <n> -R XiaoXie0627/TokenBar --remove-label <old> --add-label <new>`. To close, post the resolution with `gh issue comment <n> -R XiaoXie0627/TokenBar --body '…'` before `gh issue close <n> -R XiaoXie0627/TokenBar`. Read back the result and sync the index.

## Split and select work

- Split broad requests into independently verifiable child issues. Use `--parent <parent>` at creation or `gh issue edit <parent> -R XiaoXie0627/TokenBar --add-sub-issue <child>` afterwards. A parent relationship alone does not block work.
- Record prerequisites with `--blocked-by <n>,<n>` at creation or `gh issue edit <child> -R XiaoXie0627/TokenBar --add-blocked-by <blocker>`. If native relationships are unavailable, put `Part of #<parent>` or `Blocked by: #<n>, #<n>` at the top of the child body.
- List candidates with `gh issue list -R XiaoXie0627/TokenBar --state open --label ready-for-agent`. Check assignees and open dependencies with `gh issue view <n> -R XiaoXie0627/TokenBar --json assignees,blockedBy,body`. Check any fallback references too. Only pick unassigned work with no open blockers unless explicitly assigned to you.
- Implement one ticket per `feat-<name>` branch in a linked worktree based on `dev`. Keep the main worktree on `dev`. Verify the acceptance criteria, run relevant tests, and review the diff before requesting human approval. Commits, pushes, PRs, and merges require explicit approval. Integrate into `dev`; release to `main` only by fast-forward after all tests pass.

## Sync TODO.md

[TODO.md](../../TODO.md) is a manual index, not a second tracker. After creating, renaming, relabelling, closing, or reopening a tracked issue:

1. List open tickets with `gh issue list -R XiaoXie0627/TokenBar --state open --limit 1000 --json number,title,url,labels,state`. Look up any indexed number missing from the result individually; absence alone does not mean closed.
2. Match by issue number, not title. Add new work once under the appropriate heading. Copy the exact title, URL, type and current triage role. Use `[ ]` for open and `[x]` for closed, including `wontfix`. Do not infer a role from the checkbox.
3. Compare each changed row to GitHub. Resolve conflicts in favor of GitHub; never publish or close issues just because someone edited the checklist.
