//! 额度刷新提交边界：认证证据、持久隔离、提醒资格和调度效果；不操作原生窗口。

use super::{
    cli_proxy, detect_system_language, dsh_quota, finalize_auto_sweep, is_networked_provider,
    refresh_policy, resolve_language, storage, AuthEvidence, Authentication, Availability,
    BillingKind, IdentityEvidence, ObservedAuthentication, ProviderCapabilities,
    ProviderQuotaState, ProviderRuntimeState, QuotaAlertPayload, QuotaSnapshot, ReadFailure,
    ReadStatus, RefreshOrigin, SharedState, PROVIDER_ANTIGRAVITY, PROVIDER_DSH,
};
use crate::alerts::QuotaAlertItem;
use chrono::{DateTime, Utc};
use std::time::Instant;

pub(super) type ProbeResult = (Result<QuotaSnapshot, String>, AuthEvidence);

pub(super) fn select_probe_result(
    first: ProbeResult,
    retry: Option<ProbeResult>,
) -> (ProbeResult, Option<AuthEvidence>) {
    // 步骤1：重试未发生，或既失败又没有认证证据时，保留首次诊断和身份。
    let Some((result, evidence)) = retry else {
        return (first, None);
    };
    if evidence.authentication == Authentication::Unknown {
        return if result.is_ok() {
            ((result, first.1), None)
        } else {
            (first, None)
        };
    }
    // 步骤2：两次独立观察按原顺序交给提交边界，不让后续成功吞掉先前的退出或换号。
    ((result, evidence), Some(first.1))
}

pub(super) struct ToastReplacement {
    pub(super) old_seq: u64,
    pub(super) replacement: Option<u64>,
}

impl ProviderRuntimeState {
    pub(super) fn from_cache(cache: storage::QuotaCacheRecord) -> Self {
        // 步骤1：恢复上次成功时间，不用本次启动时间替代历史日期。
        let last_live_fetch_utc = cache
            .snapshot
            .as_ref()
            .and_then(|snap| DateTime::parse_from_rfc3339(&snap.fetched_at).ok())
            .map(|time| time.with_timezone(&Utc));
        // 步骤2：保留持久退出和已知范围作为下次比较依据，不宣称启动已登录。
        Self {
            snapshot: cache.snapshot,
            cache_generation: cache.generation,
            cache_fence_dirty: cache.fence_needs_repair,
            last_live_fetch_utc,
            observed_auth: ObservedAuthentication {
                authentication: if cache.signed_out {
                    Authentication::SignedOut
                } else {
                    Authentication::Unknown
                },
                last_known_scope: cache.scope,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    pub(super) fn observe_probe(
        &mut self,
        result: &Result<QuotaSnapshot, String>,
        evidence: AuthEvidence,
    ) -> bool {
        // 步骤1：认证证据与读取结果独立；明确退出或可靠换号先撤销旧快照及提醒代际。
        let signed_out = evidence.authentication == Authentication::SignedOut;
        let scope_changed = evidence
            .scope
            .as_ref()
            .is_some_and(|scope| self.observed_auth.last_known_scope.as_ref() != Some(scope));
        self.observed_auth.observe(evidence);
        self.read_failure = result
            .as_ref()
            .err()
            .map(|err| ReadFailure::from_diagnostic(err));
        let invalidated = signed_out || self.observed_auth.identity == IdentityEvidence::Changed;
        self.cache_dirty |= invalidated || scope_changed;
        // 步骤2：瞬态失败仅标旧；换号后即使本次没有额度，也不得再用原值补齐元数据。
        if invalidated {
            self.snapshot = None;
            self.last_live_fetch = None;
            self.last_live_fetch_utc = None;
            self.scope_epoch = self.scope_epoch.wrapping_add(1);
            self.cache_generation = self.cache_generation.saturating_add(1);
            self.cache_fence_dirty = true;
        } else if result.is_err() {
            if let Some(snapshot) = &mut self.snapshot {
                snapshot.cached = true;
            }
        }
        invalidated
    }

    fn persist_cache(&mut self, provider: &str, cache: &storage::QuotaCachePaths) {
        let signed_out = self.observed_auth.authentication == Authentication::SignedOut;
        // 步骤1：先写独立失效边界；即使快照写入失败或晚到，旧代际也无法恢复。
        if self.cache_fence_dirty {
            self.cache_fence_dirty = cache.store_fence(self.cache_generation).is_err();
        }
        // 步骤2：快照和可靠范围同一原子记录。即使边界写失败，也尝试替换旧快照。
        let record = storage::QuotaCacheRecord {
            generation: self.cache_generation,
            snapshot: if signed_out {
                None
            } else {
                self.snapshot.clone()
            },
            scope: self.observed_auth.last_known_scope.clone(),
            signed_out,
            ..Default::default()
        };
        self.cache_dirty = cache.store(&record).is_err() || self.cache_fence_dirty;
        if self.cache_dirty {
            eprintln!(
                "Could not persist quota cache for {provider}; will retry on the next probe."
            );
        }
    }

    pub(super) fn begin_probe(
        &mut self,
        provider_id: &'static str,
        origin: RefreshOrigin,
        sweep_id: Option<u64>,
    ) -> ProbeTicket {
        self.refresh_id = self.refresh_id.wrapping_add(1);
        self.refreshing = true;
        self.last_error = None;
        self.cooldown_until = None;
        self.last_attempt_utc = Some(Utc::now());
        ProbeTicket {
            provider_id,
            refresh_id: self.refresh_id,
            origin,
            sweep_id,
        }
    }

    pub(super) fn change_cli_path(&mut self, provider: &str) {
        // 步骤1：换路径撤销在途查询，旧线程和异常守卫均不能清理新一轮刷新。
        self.refresh_id = self.refresh_id.wrapping_add(1);
        self.refreshing = false;
        self.last_live_fetch = None;
        self.last_error = None;
        self.read_failure = None;
        self.observed_auth.identity = IdentityEvidence::Unknown;
        if self.observed_auth.authentication != Authentication::SignedOut {
            self.observed_auth.authentication = Authentication::Unknown;
        }
        // 步骤2：路径不是账号证据。网络额度只标历史，本地读取须从新路径重新获得。
        if !is_networked_provider(provider) {
            self.snapshot = None;
        } else if let Some(snapshot) = &mut self.snapshot {
            snapshot.cached = true;
        }
    }

    pub(super) fn publish(
        self,
        provider: &str,
        availability: Availability,
        detected_path: Option<String>,
        now: Instant,
    ) -> ProviderQuotaState {
        // 步骤1：能力和本机探测独立于认证；只发布认证状态，不泄露内部账号范围。
        let capabilities = ProviderCapabilities::for_provider(provider);
        let authentication = if capabilities.has_live_reading() {
            self.observed_auth.authentication
        } else {
            Authentication::NotApplicable
        };
        let unavailable = matches!(
            availability,
            Availability::CliMissing
                | Availability::CustomPathInvalid
                | Availability::DesktopMissing
        );
        let failure = self
            .read_failure
            .or_else(|| self.last_error.as_deref().map(ReadFailure::from_diagnostic))
            .map(|failure| {
                if unavailable && failure == ReadFailure::Other {
                    ReadFailure::CliUnavailable
                } else {
                    failure
                }
            });
        // 步骤2：从真实快照判定计费和读数新鲜度；零额度与缺失快照各自独立。
        let read_status =
            ReadStatus::for_reading(self.snapshot.as_ref(), failure.is_some(), availability);
        ProviderQuotaState {
            provider: provider.into(),
            billing: BillingKind::from_snapshot(capabilities, self.snapshot.as_ref()),
            snapshot: self.snapshot,
            refreshing: self.refreshing,
            last_error: self.last_error,
            cooldown_remaining_secs: self
                .cooldown_until
                .and_then(|until| until.checked_duration_since(now))
                .map(|d| d.as_secs().max(1)),
            detected_path,
            capabilities,
            availability,
            authentication,
            identity: self.observed_auth.identity,
            scope_epoch: self.scope_epoch,
            reading_id: self.reading_id,
            read_status,
            failure,
        }
    }
}

impl SharedState {
    pub(super) fn replace_pending_toast(&mut self, mut payload: QuotaAlertPayload) -> u64 {
        self.toast_seq = self.toast_seq.wrapping_add(1).max(1);
        payload.seq = self.toast_seq;
        self.pending_toast_alert = Some(payload);
        self.toast_seq
    }

    fn prune_pending_toast(
        &mut self,
        mut keep: impl FnMut(&Self, &QuotaAlertItem) -> bool,
    ) -> Option<ToastReplacement> {
        // 步骤1：只过滤真实提醒；若正文没变，保留原序号和正在进行的绘制。
        let mut pending = self.pending_toast_alert.take()?;
        let count = pending.items.len();
        if !pending.is_test {
            pending.items.retain(|item| keep(self, item));
        }
        if pending.items.len() == count {
            self.pending_toast_alert = Some(pending);
            return None;
        }
        // 步骤2：旧序号已绑定旧正文，部分失效也必须重新分配序号并等待新帧。
        let old_seq = pending.seq;
        let replacement = (!pending.items.is_empty()).then(|| self.replace_pending_toast(pending));
        Some(ToastReplacement {
            old_seq,
            replacement,
        })
    }

    pub(super) fn revalidate_pending_toast(&mut self) -> Option<ToastReplacement> {
        self.prune_pending_toast(Self::can_dispatch_alert)
    }

    pub(super) fn current_pending_alert(&self) -> Option<QuotaAlertPayload> {
        self.deliverable_alert(self.pending_toast_alert.clone()?)
    }

    pub(super) fn deliverable_alert(
        &self,
        mut payload: QuotaAlertPayload,
    ) -> Option<QuotaAlertPayload> {
        // 步骤1：手动测试独立于额度；真实提醒在每个异步交接点都按来源复核可用性。
        if !payload.is_test {
            let mut eligible = std::collections::HashMap::new();
            payload.items.retain(|item| {
                *eligible
                    .entry((item.provider.clone(), item.scope_epoch, item.reading_id))
                    .or_insert_with(|| self.can_dispatch_alert(item))
            });
        }
        // 步骤2：只交付仍有效的条目，空载荷不打开窗口，也不转发到主窗。
        (!payload.items.is_empty()).then_some(payload)
    }

    pub(super) fn can_dispatch_alert(&self, item: &QuotaAlertItem) -> bool {
        self.providers.get(&item.provider).is_some_and(|entry| {
            entry.scope_epoch == item.scope_epoch
                && entry.reading_id == item.reading_id
                && entry.observed_auth.authentication != Authentication::SignedOut
                && entry.snapshot.is_some()
                && ReadStatus::for_reading(
                    entry.snapshot.as_ref(),
                    entry.read_failure.is_some() || entry.last_error.is_some(),
                    super::current_availability(&item.provider, &self.settings),
                ) == ReadStatus::Fresh
        })
    }
}

#[derive(Clone, Copy)]
pub(super) struct ProbeTicket {
    pub(super) provider_id: &'static str,
    pub(super) refresh_id: u64,
    origin: RefreshOrigin,
    pub(super) sweep_id: Option<u64>,
}

pub(super) struct ProbeEffects {
    pub(super) alert: Option<QuotaAlertPayload>,
    pub(super) toast_replacement: Option<ToastReplacement>,
    pub(super) notify_scheduler: bool,
}

impl SharedState {
    pub(super) fn commit_provider_probe(
        &mut self,
        ticket: ProbeTicket,
        cache: &storage::QuotaCachePaths,
        (res, evidence): ProbeResult,
        prior_auth: Option<AuthEvidence>,
    ) -> Option<ProbeEffects> {
        // 步骤1：刷新代际过期时，不读取或修改快照、缓存、调度与提醒。
        let ProbeTicket {
            provider_id,
            refresh_id,
            origin,
            sweep_id,
        } = ticket;
        if !self
            .providers
            .get(provider_id)
            .is_some_and(|entry| entry.refreshing && entry.refresh_id == refresh_id)
        {
            return None;
        }
        let is_manual = origin == RefreshOrigin::Manual;
        let is_self_heal = origin == RefreshOrigin::SelfHeal;
        let prev_snapshot = self
            .providers
            .get(provider_id)
            .and_then(|p| p.snapshot.clone());
        let enabled = self.settings.low_quota_alert_enabled;
        let thresholds = self.settings.alert_thresholds.clone();
        let lang = resolve_language(&self.settings.language, detect_system_language());
        let theme = self.settings.theme.clone();
        let resolved_theme = self.effective_theme();
        let networked = is_networked_provider(provider_id);
        let in_auto_sweep = sweep_id.is_some()
            && self.auto_sweep.active
            && Some(self.auto_sweep.sweep_id) == sweep_id;

        // 步骤2：单独提交认证边界。先落空记录再处理同一查询里的新值，失败时保留重试标记。
        let entry = self.providers.get_mut(provider_id).unwrap();
        let earlier_boundary = prior_auth.is_some_and(|prior| entry.observe_probe(&res, prior));
        let invalidated = entry.observe_probe(&res, evidence) || earlier_boundary;
        if invalidated {
            entry.persist_cache(provider_id, cache);
            self.alert_tracker.forget_provider(provider_id);
            self.pending_hover_preview = None;
        }
        let prev_snapshot = (!invalidated).then_some(prev_snapshot).flatten();
        let res = res.and_then(|snapshot| {
            let signed_out = self.providers[provider_id].observed_auth.authentication
                == Authentication::SignedOut;
            let offline_harness = provider_id == PROVIDER_DSH
                && snapshot.source == dsh_quota::LOCAL_SOURCE
                && snapshot.groups.is_empty()
                && snapshot.balance.is_none();
            if snapshot.cached || (signed_out && !offline_harness) {
                Err(
                    "The official CLI did not provide a fresh quota reading for this session."
                        .into(),
                )
            } else {
                Ok(snapshot)
            }
        });
        // 步骤3：失败会标旧，成功也会替换读数；两者都撤销旧提醒，但不重置同账号的阈值历史。
        let toast_replacement = self.prune_pending_toast(|_, item| item.provider != provider_id);
        // 步骤4：只把新读取交给提醒和持久化；旧值与离线用量始终分开。
        let payload = match res {
            Ok(mut snapshot) => {
                snapshot.provider = provider_id.to_string();
                // 部分旧版 agy 不报告元数据；只在没有跨账号边界时沿用原标签。
                if provider_id == PROVIDER_ANTIGRAVITY {
                    if let Some(prev) = prev_snapshot.as_ref() {
                        if snapshot.account.is_none() {
                            snapshot.account = prev.account.clone();
                        }
                        if snapshot.plan.is_none() {
                            snapshot.plan = prev.plan.clone();
                        }
                    }
                }
                let changed = prev_snapshot
                    .as_ref()
                    .map(|prev| refresh_policy::quota_usage_changed(prev, &snapshot));

                // A signed-out Harness probe can succeed entirely offline.
                if networked && snapshot.source != dsh_quota::LOCAL_SOURCE {
                    if in_auto_sweep {
                        self.auto_sweep.any_succeeded = true;
                        match changed {
                            Some(true) => {
                                self.auto_sweep.any_had_prev_snapshot = true;
                                self.auto_sweep.any_changed = true;
                            }
                            Some(false) => {
                                self.auto_sweep.any_had_prev_snapshot = true;
                            }
                            None => {}
                        }
                    } else if sweep_id.is_none() && is_manual {
                        // Explicit manual success clears error/idle backoff.
                        // Cancelled/superseded auto-sweep workers (`sweep_id.is_some() && !in_auto_sweep`)
                        // and single-provider `SelfHeal` refreshes never mutate global streaks.
                        self.failure_streak = 0;
                        self.fast_recovery_pending = false;
                        self.idle_streak = 0;
                    }
                }

                let mut items = self.alert_tracker.evaluate(&snapshot, enabled, &thresholds);
                for item in &mut items {
                    item.scope_epoch = self.providers[provider_id].scope_epoch;
                    item.reading_id = refresh_id;
                }

                let entry = self.providers.entry(provider_id.to_string()).or_default();
                entry.refreshing = false;
                entry.cooldown_until = None;
                entry.reading_id = refresh_id;
                entry.snapshot = Some(snapshot);
                entry.cache_dirty = true;
                entry.last_error = None;
                entry.last_live_fetch = Some(Instant::now());
                entry.last_live_fetch_utc = Some(Utc::now());

                if items.is_empty() {
                    None
                } else {
                    Some(QuotaAlertPayload {
                        seq: 0,
                        items,
                        language: lang.to_string(),
                        theme,
                        resolved_theme,
                        is_test: false,
                        triggered_at: Utc::now().to_rfc3339(),
                    })
                }
            }
            Err(err) => {
                let transient_err = cli_proxy::looks_like_transient_network_error(&err);
                let entry = self.providers.get_mut(provider_id).unwrap();
                entry.refreshing = false;
                entry.cooldown_until = None;
                entry.last_error = Some(err);
                if networked && in_auto_sweep {
                    self.auto_sweep.any_failed = true;
                    if transient_err {
                        self.auto_sweep.any_transient_failed = true;
                    }
                }
                None
            }
        };

        let entry = self.providers.get_mut(provider_id).unwrap();
        if entry.cache_dirty {
            entry.persist_cache(provider_id, cache);
        }
        self.quota_revision = self.quota_revision.wrapping_add(1);

        // 步骤5：只在所有工作结束时推进调度，返回本轮提醒代际供发布时复核。
        let any_still_refreshing =
            self.auto_sweep.launching || self.providers.values().any(|p| p.refreshing);
        if !any_still_refreshing {
            let SharedState {
                auto_sweep,
                idle_streak,
                failure_streak,
                ..
            } = self;
            if finalize_auto_sweep(auto_sweep, idle_streak, failure_streak) {
                self.fast_recovery_pending = true;
            }
            if (!is_manual && !is_self_heal) || self.next_refresh_utc.is_none() {
                self.next_refresh_utc = None;
                self.schedule_epoch = self.schedule_epoch.wrapping_add(1);
            }
        }
        Some(ProbeEffects {
            alert: payload,
            toast_replacement,
            notify_scheduler: !any_still_refreshing,
        })
    }
}
