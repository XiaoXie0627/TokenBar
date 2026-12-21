# Issue tracker: GitHub

[TokenBar Issues](https://github.com/XiaoXie0627/TokenBar/issues) is the source of truth for specs and tickets. Use `gh` with `-R XiaoXie0627/TokenBar` even in linked worktrees. The `upstream` remote belongs to a different project.

**PRs as a request surface: no.** Triage issues only. GitHub shares numbers between issues and PRs; check the link before changing a ticket.

## Read and publish

1. Before the first write, verify `gh repo view XiaoXie0627/TokenBar --json nameWithOwner,hasIssuesEnabled`. Stop if the target differs or Issues is disabled. Only publish or change remote content when authorized.
2. Search open and closed issues before creating a ticket: `gh issue list -R XiaoXie0627/TokenBar --state all --search 'keywords in:title'`. Read the full context with `gh issue view <n> -R XiaoXie0627/TokenBar --json number,title,body,state,labels,comments,url`.
3. To publish, use `gh issue create -R XiaoXie0627/TokenBar --title '…' --label <type> --label <role> --body-file -` with the body on stdin. Describe the user-visible problem, scope, and observable acceptance criteria. List unknowns as questions rather than invented requirements. Use the [triage rules](triage-labels.md) to choose the role.
4. To change a role, use `gh issue edit <n> -R XiaoXie0627/TokenBar --remove-label <old> --add-label <new>`. To close, post the resolution with `gh issue comment <n> -R XiaoXie0627/TokenBar --body '…'` before `gh issue close <n> -R XiaoXie0627/TokenBar`. Read back the result and sync the index.

## Split and select work

- Keep one flat list of independently verifiable tasks. Start each development issue title with `T01 `, `T02 `, etc. Use the next number after the highest assigned across open and closed issues. Keep existing numbers stable; use `#N` for GitHub links and commits.
- Keep requests, context and deferred ideas outside the numbered list until scheduled. Reuse an existing issue when it becomes a task. Describe necessary inputs in the issue; do not create parent, sub-issue or blocking relationships by default.
- For agent work, consider open, unassigned `ready-for-agent` tasks in numeric T order. Check the issue and current code for required inputs before starting. Skip tasks awaiting decisions or unavailable inputs; the number is a suggested order, not a lock.
- Implement one ticket per `feat-<name>` branch in a linked worktree based on `dev`. Keep the main worktree on `dev`. Verify the acceptance criteria, run relevant tests, and review the diff before requesting human approval. Commits, pushes, PRs, and merges require explicit approval. Integrate into `dev`; release to `main` only by fast-forward after all tests pass.

## Sync TODO.md

[TODO.md](../../TODO.md) is a manual index, not a second tracker. After creating, renaming, relabelling, closing, or reopening a tracked issue:

1. List open tickets with `gh issue list -R XiaoXie0627/TokenBar --state open --limit 1000 --json number,title,url,labels,state`. Look up any indexed number missing from the result individually; absence alone does not mean closed.
2. Match by issue number, not title. List each task once in numeric T order, then unnumbered requests and notes. Copy the exact title and URL. Keep type and triage role matched to GitHub; a shared default may be stated once for the list, with exceptions on the affected rows. Use `[ ]` for open and `[x]` for closed, including `wontfix`. Do not infer a role from the checkbox.
3. Compare each changed row to GitHub. Resolve conflicts in favor of GitHub; never publish or close issues just because someone edited the checklist.
