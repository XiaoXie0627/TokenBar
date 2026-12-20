# Pair low-quota alerts with observed five-hour recovery

A countdown is not evidence of restored quota, and providers do not all expose a stable reset identifier. After a low alert, notify once when a fresh [official CLI](0002-official-cli-quota-adapters.md) reading for the same five-hour quota rises above every enabled threshold. This reports recovery, not a new billing period: do not send a second reset notification or spend tokens to start a window.

## Consequences

Scheduled checks respect manual mode and existing backoff. Weekly quotas re-arm silently. Persist only the alert history needed to suppress repeats and allow escalation, scoped by provider, group, window and reliable account identity when available. With no reliable identity, reuse the first three dimensions across restarts: a silent account change can suppress one alert, a deliberate trade-off against repeated notifications.

Keep eligibility separate from delivery. Choose one channel (visible app, otherwise native notification, otherwise desktop Toast); a failed attempt is not proof that the user was notified. Do not put account details or raw errors in system notifications.
