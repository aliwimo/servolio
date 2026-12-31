use crate::app::AppStore;
use crate::features::machine_ops::open_external_url;
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{
    AppButton, AppInput, empty_state, grouped_list_card, machine_status_badge, mono_text,
    page_container, subtle_pill,
};
use gpui::{
    AppContext, ClipboardItem, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, Sizable};

/// Ports Page (`servolio_open_ports`) showing listening TCP/UDP ports for the selected machine
/// with search filter and `Open` / `Forward` / `Copy` / `Terminate` actions.
pub struct OpenPortsPage {
    store: Entity<AppStore>,
    search_input: Entity<InputState>,
}

impl OpenPortsPage {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Filter port, process, or PID...")
        });
        Self {
            store,
            search_input,
        }
    }
}

impl Render for OpenPortsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);
        let query = self.search_input.read(cx).value().trim().to_lowercase();
        let state = self.store.read(cx);
        let selected_machine = state.selected_machine().cloned();
        let selected_machine_id = selected_machine
            .as_ref()
            .map(|m| m.id.clone())
            .unwrap_or_default();
        let machine_ports: Vec<_> = state
            .open_ports
            .iter()
            .filter(|p| p.machine_id == selected_machine_id)
            .cloned()
            .collect();
        let total_ports = machine_ports.len();

        // Filter ports by query
        let filtered_ports: Vec<_> = machine_ports
            .iter()
            .filter(|p| {
                if query.is_empty() {
                    return true;
                }
                p.port.to_string().contains(&query)
                    || p.process_name.to_lowercase().contains(&query)
                    || p.command_line.to_lowercase().contains(&query)
                    || p.bind_address.to_lowercase().contains(&query)
                    || p.pid
                        .map(|id| id.to_string().contains(&query))
                        .unwrap_or(false)
                    || p.tag
                        .as_ref()
                        .map(|t| t.to_lowercase().contains(&query))
                        .unwrap_or(false)
            })
            .cloned()
            .collect();

        // Build section for the selected machine only
        let mut machine_sections = Vec::new();
        if let Some(m) = selected_machine.as_ref() {
            let m_ports = filtered_ports.clone();
            if !m_ports.is_empty() {

            let is_local = m.is_local();
            let host_meta = if is_local {
                m.metrics
                    .as_ref()
                    .map(|mt| mt.hostname.clone())
                    .unwrap_or_else(|| "localhost".to_string())
            } else {
                format!("ssh · {}", m.display_target())
            };
            let m_for_forward = m.clone();

            machine_sections.push(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(DesignTokens::GAP_SM)
                    // Machine section header
                    .child(
                        div()
                            .px_1()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        Icon::new(if is_local {
                                            IconName::Laptop
                                        } else {
                                            IconName::Server
                                        })
                                        .small()
                                        .text_color(pal.on_surface_variant),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(15.0))
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(pal.on_surface)
                                            .child(m.name.clone()),
                                    )
                                    .child(
                                        mono_text(host_meta, cx)
                                            .text_xs()
                                            .text_color(pal.on_surface_variant),
                                    )
                                    .child(machine_status_badge(&m.status, cx)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(pal.on_surface_variant)
                                    .child(format!("{} listening", m_ports.len())),
                            ),
                    )
                    // Grouped port rows
                    .child(
                        grouped_list_card(cx).children(m_ports.into_iter().enumerate().map(
                            |(idx, entry)| {
                                let is_web_port = matches!(
                                    entry.port,
                                    80 | 443 | 3000..=3010 | 4000 | 4200 | 5000 | 5173 | 8000 | 8080 | 8888
                                );
                                let port_color = if is_web_port {
                                    pal.text_accent
                                } else {
                                    pal.on_surface
                                };

                                let pid_prefix = entry
                                    .pid
                                    .map(|p| format!("PID {} · ", p))
                                    .unwrap_or_default();
                                let cmd_summary = format!("{}{}", pid_prefix, entry.command_line);

                                let copy_addr = if is_local {
                                    format!("127.0.0.1:{}", entry.port)
                                } else {
                                    format!("{}:{}", m_for_forward.host, entry.port)
                                };
                                let open_url = format!("http://127.0.0.1:{}", entry.port);
                                let ssh_forward_cmd = format!(
                                    "ssh -N -L {}:127.0.0.1:{} {}@{} -p {}",
                                    entry.port,
                                    entry.port,
                                    m_for_forward.username,
                                    m_for_forward.host,
                                    m_for_forward.port
                                );
                                let entry_kill = entry.clone();
                                let store_kill = self.store.clone();
                                let store_fwd = self.store.clone();
                                let mid_id = entry.machine_id.clone();

                                div()
                                    .id(SharedString::from(format!("port-row-{}-{}", mid_id, idx)))
                                    .w_full()
                                    .px_6()
                                    .py_4()
                                    .when(idx > 0, |d| {
                                        d.border_t_1().border_color(pal.outline_variant)
                                    })
                                    .hover(move |s| s.bg(pal.card_hover))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_4()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .items_center()
                                            .gap_6()
                                            // Port & protocol column
                                            .child(
                                                div()
                                                    .w(px(104.0))
                                                    .flex_shrink_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_0p5()
                                                    .child(
                                                        mono_text(format!(":{}", entry.port), cx)
                                                            .text_size(px(13.0))
                                                            .font_weight(gpui::FontWeight::MEDIUM)
                                                            .text_color(port_color),
                                                    )
                                                    .child(
                                                        mono_text(
                                                            format!(
                                                                "{} · {}",
                                                                entry.protocol, entry.bind_address
                                                            ),
                                                            cx,
                                                        )
                                                        .text_xs()
                                                        .text_color(pal.on_surface_variant)
                                                        .truncate(),
                                                    ),
                                            )
                                            // Process & command column
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_1()
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap_2()
                                                            .child(
                                                                div()
                                                                    .text_size(px(15.0))
                                                                    .font_weight(
                                                                        gpui::FontWeight::SEMIBOLD,
                                                                    )
                                                                    .text_color(pal.on_surface)
                                                                    .truncate()
                                                                    .child(
                                                                        entry.process_name.clone(),
                                                                    ),
                                                            )
                                                            .when_some(
                                                                entry.tag.clone(),
                                                                |d, tag| {
                                                                    if tag == "Public" {
                                                                        d.child(
                                                                            div()
                                                                                .px_2()
                                                                                .py(px(2.0))
                                                                                .rounded(
                                                                                    DesignTokens::RADIUS_SM,
                                                                                )
                                                                                .bg(pal
                                                                                    .warning_container)
                                                                                .text_xs()
                                                                                .font_weight(
                                                                                    gpui::FontWeight::SEMIBOLD,
                                                                                )
                                                                                .text_color(
                                                                                    pal.on_warning_container,
                                                                                )
                                                                                .child(tag),
                                                                        )
                                                                    } else {
                                                                        d.child(subtle_pill(
                                                                            tag, cx,
                                                                        ))
                                                                    }
                                                                },
                                                            ),
                                                    )
                                                    .child(
                                                        mono_text(cmd_summary, cx)
                                                            .text_xs()
                                                            .text_color(pal.on_surface_variant)
                                                            .truncate(),
                                                    ),
                                            ),
                                    )
                                    // Row actions
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .when(is_local && is_web_port, |d| {
                                                d.child(
                                                    AppButton::new(SharedString::from(format!(
                                                        "port-open-{}-{}",
                                                        mid_id, idx
                                                    )))
                                                    .outline()
                                                    .sm()
                                                    .icon(IconName::ExternalLink)
                                                    .label("Open")
                                                    .tooltip("Open in browser")
                                                    .on_click(move |_, window, cx| {
                                                        if let Err(e) = open_external_url(&open_url)
                                                        {
                                                            AppStore::toast_error(e, window, cx);
                                                        }
                                                    }),
                                                )
                                            })
                                            .when(!is_local, |d| {
                                                d.child(
                                                    AppButton::new(SharedString::from(format!(
                                                        "port-fwd-{}-{}",
                                                        mid_id, idx
                                                    )))
                                                    .outline()
                                                    .sm()
                                                    .icon(IconName::ArrowLeftRight)
                                                    .label("Forward")
                                                    .tooltip("Start local SSH port forward")
                                                    .on_click(move |_, window, cx| {
                                                        let cmd_txt = ssh_forward_cmd.clone();
                                                        store_fwd.update(cx, |s, cx| {
                                                            s.run_quick_command(
                                                                cmd_txt, window, cx,
                                                            );
                                                        });
                                                    }),
                                                )
                                            })
                                            .child(
                                                AppButton::new(SharedString::from(format!(
                                                    "port-copy-{}-{}",
                                                    mid_id, idx
                                                )))
                                                .ghost()
                                                .icon_only_sm()
                                                .icon(IconName::Copy)
                                                .tooltip("Copy address")
                                                .on_click(move |_, window, cx| {
                                                    cx.write_to_clipboard(
                                                        ClipboardItem::new_string(
                                                            copy_addr.clone(),
                                                        ),
                                                    );
                                                    AppStore::toast_success(
                                                        "Address copied",
                                                        window,
                                                        cx,
                                                    );
                                                }),
                                            )
                                            .when(entry.pid.is_some(), |d| {
                                                d.child(
                                                    AppButton::new(SharedString::from(format!(
                                                        "port-kill-{}-{}",
                                                        mid_id, idx
                                                    )))
                                                    .ghost()
                                                    .icon_only_sm()
                                                    .icon(IconName::Close)
                                                    .tooltip("Terminate process")
                                                    .on_click(move |_, window, cx| {
                                                        AppStore::request_kill_port_process(
                                                            store_kill.clone(),
                                                            entry_kill.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    }),
                                                )
                                            }),
                                    )
                            },
                        )),
                    )
                    .into_any_element(),
            );
            }
        }

        let summary_text = if query.is_empty() {
            format!(
                "{} listening {}",
                total_ports,
                if total_ports == 1 { "port" } else { "ports" }
            )
        } else {
            format!("{} of {} listening ports", filtered_ports.len(), total_ports)
        };

        div()
            .id("open-ports-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(DesignTokens::PAGE_PADDING)
            .child(
                page_container()
                    // Summary & Search Bar
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_4()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(pal.on_surface_variant)
                                    .child(summary_text),
                            )
                            .child(
                                div()
                                    .w(px(256.0))
                                    .child(
                                        AppInput::new(&self.search_input)
                                            .prefix(
                                                Icon::new(IconName::Search)
                                                    .xsmall()
                                                    .text_color(pal.on_surface_variant),
                                            )
                                            .cleanable(true),
                                    ),
                            ),
                    )
                    .when(machine_sections.is_empty(), |el| {
                        el.child(empty_state(
                            "No listening ports found",
                            "Click 'Refresh' in the top bar or start a dev server to inspect active ports.",
                            IconName::Network,
                            cx,
                        ))
                    })
                    .children(machine_sections),
            )
    }
}
