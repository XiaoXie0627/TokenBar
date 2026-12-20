# TokenBar

TokenBar helps people track what they have used in AI coding tools and how much of their allowance remains. Those are different measurements: a local token count does not establish a remaining quota.

## Language

### Allowances and alerts

**Provider**（提供方）: A service or coding tool whose allowance, balance, or usage TokenBar tracks. Some providers expose only local usage.

**Quota**（额度）: A **Provider**'s allowance for a **Usage Window**, expressed in terms of how much is used or remains. An unavailable reading does not mean the allowance is exhausted.
_Avoid_: Token count, account balance

**Quota Group**（额度组）: A set of models that share a **Quota** for a given **Usage Window**. A group can have both five-hour and weekly limits.

**Usage Window**（额度周期）: The period over which a **Provider** applies a **Quota**, such as five hours (5H) or a week. It is distinct from a date range selected for reporting.
_Avoid_: Refresh interval

**Quota Snapshot**（额度快照）: A point-in-time reading from one **Provider**. A cached reading describes the last successful observation, not necessarily the current allowance.

**Low-Quota Alert**（低额度提醒）: A notification that the remaining **Quota** for a **Quota Group** and **Usage Window** has reached or fallen below a configured threshold.

**Quota Recovery**（额度恢复）: The first confirmed return above all enabled low-quota thresholds after a **Low-Quota Alert** for the same **Provider**, **Quota Group** and **Usage Window**. It does not establish that a new period has begun.
_Avoid_: Quota reset, refill to 100%

**Account Balance**（账户余额）: Monetary credit available with a **Provider**, distinct from a percentage allowance that resets periodically.

### Usage and reporting

**Token Usage**（Token 用量）: Token consumption recorded for supported activity over a selected period. It reflects the available history, not necessarily every request billed by a **Provider**.

**Token Index**（Token 索引）: A shared record of observed **Token Usage** behind the overview, model breakdowns, and daily totals.

**Replay**（年度报告）: A year-in-review of recorded activity for the selected year and sources. A video is one presentation of the report, not the report itself.

### Provider access

**CLI Adapter**（命令行适配器）: The connection between a **Provider**'s official command-line tool and TokenBar's shared view of allowances or balances.

**Zero-OAuth**（零 OAuth）: The trust boundary that leaves authentication and vendor communication with the official tool. TokenBar does not take custody of the user's credentials.
_Avoid_: No login required
