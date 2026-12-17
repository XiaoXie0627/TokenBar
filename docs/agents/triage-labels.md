# Triage labels

Use one triage role per open ticket. Keep type labels such as `bug`, `enhancement`, or `documentation` independent of readiness.

| Label in mattpocock/skills | Label in our tracker | When to use it |
| --- | --- | --- |
| `needs-triage` | `needs-triage` | A maintainer must assess the problem, scope, or priority. |
| `needs-info` | `needs-info` | A specific missing detail prevents assessment. List the questions or reproduction steps needed. |
| `ready-for-agent` | `ready-for-agent` | Scope and acceptance criteria are explicit, and an agent can implement and verify the change without a product decision. |
| `ready-for-human` | `ready-for-human` | The task is understood but requires human judgment or implementation. |
| `wontfix` | `wontfix` | A maintainer has decided not to pursue it. Record the reason and close the issue. |

When new information arrives, reassess the ticket rather than automatically promoting it to `ready-for-agent`. Track dependencies separately: a well-specified ticket can still have open blockers. Follow the [tracker workflow](issue-tracker.md) to change roles and refresh the index.
