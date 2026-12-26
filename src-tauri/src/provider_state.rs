use crate::pty_quota::QuotaSnapshot;
use crate::storage::{
    PROVIDER_CODEBUDDY, PROVIDER_COMMANDCODE, PROVIDER_DOUBAOWORK, PROVIDER_DSH, PROVIDER_MINIMAX,
    PROVIDER_QODER, PROVIDER_TRAE, PROVIDER_WORKBUDDY,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, Serialize)]
pub struct ProviderCapabilities {
    pub percentage_quota: bool,
    pub account_balance: bool,
    pub local_usage: bool,
    pub official_cli: bool,
}

impl ProviderCapabilities {
    pub(crate) fn for_provider(provider: &str) -> Self {
        Self {
            percentage_quota: !matches!(
                provider,
                PROVIDER_CODEBUDDY
                    | PROVIDER_QODER
                    | PROVIDER_TRAE
                    | PROVIDER_COMMANDCODE
                    | PROVIDER_WORKBUDDY
                    | PROVIDER_DOUBAOWORK
                    | PROVIDER_DSH
            ),
            account_balance: matches!(provider, PROVIDER_DSH | PROVIDER_MINIMAX),
            local_usage: true,
            official_cli: !matches!(provider, PROVIDER_WORKBUDDY | PROVIDER_DOUBAOWORK),
        }
    }

    pub(crate) fn has_live_reading(self) -> bool {
        self.percentage_quota || self.account_balance
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    CliDetected,
    CliMissing,
    CustomPathInvalid,
    LocalUsageOnly,
    DesktopDetected,
    DesktopMissing,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Authentication {
    #[default]
    Unknown,
    SignedIn,
    SignedOut,
    NotRequired,
    NotApplicable,
}

/// Official account metadata only. Do not build this from a display badge, cached snapshot,
/// CLI path, API key or organization name. Deliberately not serialized into WebViews.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct AccountScope([u8; 32]);

#[derive(Default)]
pub(crate) struct AuthEvidence {
    pub(crate) authentication: Authentication,
    pub(crate) scope: Option<AccountScope>,
}

impl AuthEvidence {
    pub(crate) fn signed_in(&mut self, official_email: Option<&str>) {
        // 步骤1：先确认登录，只有合法的官方邮箱才提供可比较的账号范围。
        self.authentication = Authentication::SignedIn;
        self.scope = official_email
            .map(str::trim)
            .filter(|value| {
                value.split_once('@').is_some_and(|(name, domain)| {
                    !name.is_empty()
                        && !domain.is_empty()
                        && !value.chars().any(char::is_whitespace)
                })
            })
            .map(|value| {
                // 步骤2：统一大小写后仅保留摘要，供后续比较，不下发原始邮箱。
                let digest = Sha256::digest(value.to_ascii_lowercase().as_bytes());
                AccountScope(digest.into())
            });
    }

    pub(crate) fn complete_from_reading(&mut self, provider: &str, snapshot: &QuotaSnapshot) {
        // 步骤1：明确证据优先；缓存与离线读数均不能补充本次登录状态。
        let caps = ProviderCapabilities::for_provider(provider);
        if self.authentication != Authentication::Unknown
            || snapshot.cached
            || !caps.has_live_reading()
        {
            return;
        }
        // 步骤2：仅用官方实时计费类型推断会话，不从展示名称、套餐或余额猜测账号范围。
        match BillingKind::from_snapshot(caps, Some(snapshot)) {
            BillingKind::Percentage | BillingKind::Balance | BillingKind::NoPersonalQuota => {
                self.signed_in(None)
            }
            BillingKind::ApiKey => self.not_required(),
            _ => {}
        }
    }

    pub(crate) fn signed_out(&mut self) {
        self.authentication = Authentication::SignedOut;
        self.scope = None;
    }

    pub(crate) fn not_required(&mut self) {
        self.authentication = Authentication::NotRequired;
        self.scope = None;
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentityEvidence {
    #[default]
    Unknown,
    Known,
    Changed,
}

#[derive(Default, Clone)]
pub(crate) struct ObservedAuthentication {
    pub(crate) authentication: Authentication,
    pub(crate) identity: IdentityEvidence,
    pub(crate) last_known_scope: Option<AccountScope>,
}

impl ObservedAuthentication {
    pub(crate) fn observe(&mut self, evidence: AuthEvidence) {
        // 步骤1：只用本次明确认证证据更新会话；读取失败不等于登录状态变化。
        if evidence.authentication != Authentication::Unknown {
            self.authentication = evidence.authentication;
        }
        // 步骤2：只有两次可信账号范围才可确认换号；未知身份不覆盖上次可信范围。
        self.identity = match evidence.scope {
            Some(scope) => {
                let changed = self
                    .last_known_scope
                    .as_ref()
                    .is_some_and(|old| *old != scope);
                self.last_known_scope = Some(scope);
                if changed {
                    IdentityEvidence::Changed
                } else {
                    IdentityEvidence::Known
                }
            }
            None => IdentityEvidence::Unknown,
        };
        // 步骤3：明确退出后结束原范围，供后续快照失效处理，不从旧显示字段恢复身份。
        if evidence.authentication == Authentication::SignedOut {
            self.last_known_scope = None;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadStatus {
    Unobserved,
    Fresh,
    Stale,
    Failed,
}

impl ReadStatus {
    pub(crate) fn for_reading(
        snapshot: Option<&QuotaSnapshot>,
        failed: bool,
        availability: Availability,
    ) -> Self {
        // 步骤1：仅本地日志允许离线读数，但不能证明实时额度或余额依然可用。
        let available = match availability {
            Availability::CliDetected | Availability::DesktopDetected => true,
            Availability::LocalUsageOnly => {
                snapshot.is_some_and(|snap| snap.balance.is_none() && snap.groups.is_empty())
            }
            _ => false,
        };
        // 步骤2：统一窗口、托盘与提醒的可信度判断，不把历史读数当成新观测。
        match snapshot {
            Some(snap) if snap.cached || failed || !available => Self::Stale,
            Some(_) => Self::Fresh,
            None if failed => Self::Failed,
            None => Self::Unobserved,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadFailure {
    ProxyAuthentication,
    Timeout,
    CliUnavailable,
    Other,
}

impl ReadFailure {
    pub(crate) fn rpc_proxy_message(error: &serde_json::Value) -> Option<&'static str> {
        [
            "/code",
            "/status",
            "/statusCode",
            "/data/code",
            "/data/status",
            "/data/statusCode",
        ]
        .iter()
        .filter_map(|path| error.pointer(path))
        .any(|code| code.as_i64() == Some(407) || code.as_str() == Some("407"))
        .then_some("Proxy authentication required (HTTP 407).")
    }

    pub(crate) fn from_diagnostic(error: &str) -> Self {
        // 只分类传输诊断；绝不从错误文本设置登录证据。
        let lower = error.to_ascii_lowercase();
        if lower.contains("proxy authentication")
            || lower.contains("http 407")
            || lower.contains("status 407")
            || lower.contains("status: 407")
            || lower.contains("status code 407")
            || lower.starts_with("407 ")
            || (lower.contains("proxy")
                && lower
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .any(|word| word == "407"))
        {
            Self::ProxyAuthentication
        } else if lower.contains("timed out") || lower.contains("timeout") {
            Self::Timeout
        } else {
            Self::Other
        }
    }

    pub(crate) fn safe_transport_message(error: &str) -> Option<&'static str> {
        match Self::from_diagnostic(error) {
            Self::ProxyAuthentication => Some("Proxy authentication required (HTTP 407)."),
            Self::Timeout => Some("The official CLI request timed out."),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BillingKind {
    Unknown,
    Percentage,
    Balance,
    LocalUsage,
    ApiKey,
    NoPersonalQuota,
}

impl BillingKind {
    pub(crate) fn from_snapshot(
        caps: ProviderCapabilities,
        snapshot: Option<&QuotaSnapshot>,
    ) -> Self {
        // 步骤1：优先使用能力、钱包和周期等结构化证据，计划展示文案不决定新读数类型。
        if !caps.has_live_reading() {
            return Self::LocalUsage;
        }
        let Some(snapshot) = snapshot else {
            return Self::Unknown;
        };
        if snapshot.balance.is_some() {
            return Self::Balance;
        }
        if !snapshot.groups.is_empty() {
            return Self::Percentage;
        }
        if snapshot.source == crate::dsh_quota::LOCAL_SOURCE {
            return Self::LocalUsage;
        }
        if let Some(kind) = snapshot.billing {
            return kind;
        }
        // 步骤2：只兼容没有类型字段的旧缓存；新读数缺少证据时保持未知。
        if !snapshot.cached {
            return Self::Unknown;
        }
        let plan = snapshot
            .plan
            .as_deref()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if plan.starts_with("api balance") {
            Self::Balance
        } else if ["api key", "apikey", "bedrock", "vertex", "foundry"]
            .iter()
            .any(|kind| plan.contains(kind))
        {
            Self::ApiKey
        } else if snapshot.provider == crate::storage::PROVIDER_GROK
            && plan
                .split(|c: char| !c.is_alphanumeric())
                .any(|word| word == "team")
        {
            Self::NoPersonalQuota
        } else {
            Self::Unknown
        }
    }
}
