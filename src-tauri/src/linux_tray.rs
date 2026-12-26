//! Linux panels can show a native AppIndicator label, a menu and a tooltip.
//! Keep both in sync with the quota and token choices in Settings.
use crate::{provider_display_name, tray_render::TrayRenderPlan};

pub(super) fn summary(plan: &TrayRenderPlan, zh: bool) -> Vec<String> {
    let mut lines = Vec::new();
    for item in &plan.quota_items {
        let metric = match (zh, item.label.as_str()) {
            (true, "Weekly") => "周额度",
            (true, "Session") => "5 小时",
            (true, "Monthly") => "月额度",
            (true, "Quota") => "额度",
            (_, label) => label,
        };
        let history = item
            .stale_since
            .as_deref()
            .map(|time| format!(" · {}", crate::tray_stale_label(time, zh)))
            .unwrap_or_default();
        lines.push(format!(
            "{} · {metric} {}{history}",
            provider_display_name(item.provider),
            item.value
        ));
    }
    if let Some(tokens) = &plan.tokens {
        let today = if zh { "今日" } else { "Today" };
        lines.push(format!("{today} · {} Tokens", tokens.value));
    }
    lines
}

// The Tauri tray exposes Title, but Ubuntu's panel reads XAyatanaLabel.
// Use the same StatusNotifierItem for the icon, live label and menu.
pub(super) fn panel_label(plan: &TrayRenderPlan) -> String {
    let mut parts = Vec::new();
    for item in plan.quota_items.iter().take(3) {
        let name = match item.provider {
            "claude" => "Claude",
            "kimi" => "Kimi",
            provider => provider_display_name(provider),
        };
        parts.push(format!("{name} {}", item.value));
    }
    if let Some(tokens) = &plan.tokens {
        parts.push(tokens.value.clone());
    }
    parts.join(" · ")
}

#[cfg(target_os = "linux")]
pub(super) mod indicator {
    use ksni::{blocking::TrayMethods, menu::StandardItem, MenuItem};
    use tauri::{AppHandle, Manager};

    pub(crate) type Handle = ksni::blocking::Handle<Indicator>;

    pub(crate) struct Indicator {
        app: AppHandle,
        icon: ksni::Icon,
        pub(crate) label: String,
        pub(crate) lines: Vec<String>,
        pub(crate) tooltip: String,
        pub(crate) zh: bool,
    }

    impl Indicator {
        fn dispatch(&self, action: &'static str) {
            // Release the ksni state lock before a UI action can update the tray.
            let app = self.app.clone();
            let _ = self.app.run_on_main_thread(move || {
                let state = app.state::<crate::AppStateHandle>();
                crate::tray_action(&app, &state, action);
            });
        }
    }

    impl ksni::Tray for Indicator {
        fn id(&self) -> String {
            "tokenbar".into()
        }
        fn title(&self) -> String {
            "TokenBar".into()
        }
        fn x_ayatana_label(&self) -> String {
            self.label.clone()
        }
        fn icon_pixmap(&self) -> Vec<ksni::Icon> {
            vec![self.icon.clone()]
        }
        fn tool_tip(&self) -> ksni::ToolTip {
            ksni::ToolTip {
                title: "TokenBar".into(),
                description: self.tooltip.clone(),
                ..Default::default()
            }
        }
        fn activate(&mut self, _: i32, _: i32) {
            self.dispatch("toggle");
        }
        fn menu(&self) -> Vec<MenuItem<Self>> {
            let mut menu = Vec::new();
            for line in &self.lines {
                menu.push(
                    StandardItem {
                        label: line.clone(),
                        enabled: false,
                        ..Default::default()
                    }
                    .into(),
                );
            }
            if !menu.is_empty() {
                menu.push(MenuItem::Separator);
            }
            for (action, label) in crate::tray_actions(self.zh) {
                if action == "quit" {
                    menu.push(MenuItem::Separator);
                }
                menu.push(
                    StandardItem {
                        label: label.into(),
                        activate: Box::new(move |item: &mut Self| item.dispatch(action)),
                        ..Default::default()
                    }
                    .into(),
                );
            }
            menu
        }
    }

    pub(crate) fn start(
        app: &AppHandle,
        image: &tauri::image::Image<'_>,
        zh: bool,
    ) -> Result<(), ksni::Error> {
        let mut data = image.rgba().to_vec();
        for pixel in data.as_chunks_mut::<4>().0 {
            pixel.rotate_right(1); // StatusNotifierItem expects ARGB in network order.
        }
        let indicator = Indicator {
            app: app.clone(),
            icon: ksni::Icon {
                width: image.width() as i32,
                height: image.height() as i32,
                data,
            },
            label: String::new(),
            lines: Vec::new(),
            tooltip: String::new(),
            zh,
        };
        app.manage(indicator.assume_sni_available(true).spawn()?);
        Ok(())
    }
}

// Watchers can list a well-known service, a unique bus name, or either name
// followed by its object path. Check the owner PID instead of guessing ksni's ID.
#[cfg(target_os = "linux")]
async fn panel_has_our_item(
    watcher: &zbus::Proxy<'_>,
    bus: &zbus::fdo::DBusProxy<'_>,
) -> zbus::Result<bool> {
    if !watcher
        .get_property::<bool>("IsStatusNotifierHostRegistered")
        .await?
    {
        return Ok(false);
    }
    let items: Vec<String> = watcher
        .get_property("RegisteredStatusNotifierItems")
        .await?;
    for item in &items {
        let service = item.split('/').next().unwrap_or_default();
        let Ok(name) = zbus::names::BusName::try_from(service) else {
            continue;
        };
        if bus.get_connection_unix_process_id(name).await.ok() == Some(std::process::id()) {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(target_os = "linux")]
pub(super) async fn watch_panel(mut changed: impl FnMut(bool)) -> zbus::Result<()> {
    use futures_lite::StreamExt;
    use std::time::Duration;
    use zbus::{fdo::DBusProxy, proxy::CacheProperties, Connection, Proxy};

    const WATCHER: &str = "org.kde.StatusNotifierWatcher";
    const PATH: &str = "/StatusNotifierWatcher";
    let connection = Connection::session().await?;
    let bus = DBusProxy::new(&connection).await?;
    let watcher = zbus::proxy::Builder::<Proxy<'_>>::new(&connection)
        .destination(WATCHER)?
        .interface(WATCHER)?
        .path(PATH)?
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    let properties = Proxy::new(
        &connection,
        WATCHER,
        PATH,
        "org.freedesktop.DBus.Properties",
    )
    .await?;

    // Subscribe before reading. The panel can come and go without changing the
    // watcher owner, and ksni can register after the watcher appears.
    let owners = watcher.receive_owner_changed().await?.map(|_| ());
    let registrations = watcher.receive_all_signals().await?.map(|_| ());
    let property_changes = properties
        .receive_signal_with_args("PropertiesChanged", &[(0, WATCHER)])
        .await?
        .map(|_| ());
    let mut events = owners.or(registrations).or(property_changes);
    loop {
        let available =
            tokio::time::timeout(Duration::from_secs(1), panel_has_our_item(&watcher, &bus)).await;
        changed(matches!(available, Ok(Ok(true))));
        if events.next().await.is_none() {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{storage::AppSettings, tray_render};
    use std::collections::BTreeMap;

    #[test]
    fn panel_limits_quotas_but_preserves_the_full_menu_and_tokens() {
        let mut plan = TrayRenderPlan {
            quota_items: ["codex", "claude", "kimi", "grok"]
                .map(|provider| tray_render::TrayQuotaItem {
                    stale_since: None,
                    provider,
                    label: "Weekly".into(),
                    value: "82%".into(),
                })
                .to_vec(),
            tokens: Some(tray_render::TrayTokensItem {
                label: "Tokens".into(),
                value: "1.2M".into(),
            }),
        };
        assert_eq!(
            panel_label(&plan),
            "Codex 82% · Claude 82% · Kimi 82% · 1.2M"
        );
        assert_eq!(summary(&plan, false).len(), 5);
        plan.quota_items.clear();
        assert_eq!(panel_label(&plan), "1.2M");
        plan.tokens = None;
        assert!(panel_label(&plan).is_empty());
    }

    #[test]
    fn linux_tray_respects_pinned_providers_metric_and_tokens() {
        let mut settings = AppSettings {
            show_tray_title: true,
            show_tray_tokens: true,
            tray_quota_providers: vec!["codex".into(), "claude".into()],
            hidden_providers: vec!["claude".into()],
            tray_quota_metric: "session".into(),
            ..Default::default()
        };
        let plan = |settings: &AppSettings| {
            tray_render::build_tray_render_plan(
                settings,
                &BTreeMap::new(),
                &BTreeMap::from([("codex".into(), true)]),
                Some("18K".into()),
            )
        };
        assert_eq!(
            summary(&plan(&settings), true),
            ["Codex · 5 小时 …", "今日 · 18K Tokens"]
        );
        assert_eq!(
            summary(&plan(&settings), false),
            ["Codex · Session …", "Today · 18K Tokens"]
        );
        settings.show_tray_title = false;
        assert_eq!(summary(&plan(&settings), false), ["Today · 18K Tokens"]);
        settings.show_tray_tokens = false;
        assert!(summary(&plan(&settings), true).is_empty());
    }
}
