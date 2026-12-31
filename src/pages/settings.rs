use crate::app::AppStore;
use crate::entities::{ShortcutAction, ThemePreference};
use crate::shared::assets::APP_ICON_PATH;
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{AppButton, AppInput, AppToggle, mono_text, open_confirm_dialog, surface_card};
use gpui::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    PathPromptOptions, Render, StatefulInteractiveElement, Styled, Window, div, img,
    prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};

const SECTION_KEYWORDS: [(SettingsSection, &str); 6] = [
    (
        SettingsSection::Appearance,
        "appearance theme light dark system",
    ),
    (SettingsSection::Execution, "execution terminal auto open"),
    (
        SettingsSection::Ssh,
        "ssh remote port identity key auto connect",
    ),
    (SettingsSection::Shortcuts, "keyboard shortcuts keybindings"),
    (SettingsSection::Storage, "storage sqlite database db"),
    (SettingsSection::About, "about servolio version"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsSection {
    All,
    Appearance,
    Execution,
    Ssh,
    Shortcuts,
    Storage,
    About,
}

pub struct SettingsPage {
    store: Entity<AppStore>,
    search_input: Entity<InputState>,
    ssh_port_input: Entity<InputState>,
    ssh_key_input: Entity<InputState>,
    active_section: SettingsSection,
    scroll_handle: gpui::ScrollHandle,
}

impl SettingsPage {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = store.read(cx).settings.clone();
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search settings..."));
        let ssh_port_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("22");
            s.set_value(settings.default_ssh_port.to_string(), window, cx);
            s
        });
        let ssh_key_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("~/.ssh/id_ed25519");
            s.set_value(settings.default_ssh_key, window, cx);
            s
        });
        Self {
            store,
            search_input,
            ssh_port_input,
            ssh_key_input,
            active_section: SettingsSection::All,
            scroll_handle: gpui::ScrollHandle::new(),
        }
    }

    fn settings_card(cx: &App) -> gpui::Div {
        surface_card(cx)
            .flex_shrink_0()
            .p_0()
            .rounded(DesignTokens::RADIUS_LG)
            .flex()
            .flex_col()
    }

    fn settings_card_header(
        title: &'static str,
        description: &'static str,
        action: Option<gpui::AnyElement>,
        cx: &App,
    ) -> impl IntoElement {
        let mut row = div()
            .px_5()
            .py_4()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(cx.theme().foreground)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(description),
                    ),
            );
        if let Some(act) = action {
            row = row.child(act);
        }
        row
    }

    fn setting_row(
        title: &'static str,
        description: &'static str,
        control: impl IntoElement,
        cx: &App,
    ) -> impl IntoElement {
        div()
            .px_5()
            .py_4()
            .border_t_1()
            .border_color(cx.theme().border)
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(cx.theme().foreground)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(description),
                    ),
            )
            .child(div().flex_shrink_0().child(control))
    }

    fn nav_link(
        &self,
        id: &'static str,
        label: &'static str,
        section: SettingsSection,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let pal = studio_palette(cx);
        let is_active = self.active_section == section;
        div()
            .id(id)
            .debug_selector(move || id.to_string())
            .px_2p5()
            .py_1p5()
            .rounded(DesignTokens::RADIUS_MD)
            .cursor_pointer()
            .when(is_active, |d| {
                d.bg(pal.surface_lowest)
                    .shadow_xs()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(pal.on_surface)
            })
            .when(!is_active, |d| {
                d.text_color(pal.on_surface_variant)
                    .hover(move |s| s.bg(pal.surface_low).text_color(pal.on_surface))
            })
            .text_size(px(13.0))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.active_section = section;
                if section == SettingsSection::All {
                    this.scroll_handle.scroll_to_top_of_item(0);
                } else {
                    let mut query = this.search_input.read(cx).value().trim().to_lowercase();
                    let matches_section = SECTION_KEYWORDS
                        .iter()
                        .find(|(s, _)| *s == section)
                        .is_some_and(|(_, kw)| query.is_empty() || kw.contains(&query));

                    if !matches_section {
                        this.search_input.update(cx, |inp, cx| {
                            inp.set_value("", window, cx);
                        });
                        query.clear();
                    }

                    // Child 0 is the first visible section card (or header spacer)
                    let mut child_ix = 1usize;
                    for (sec, kw) in SECTION_KEYWORDS {
                        if query.is_empty() || kw.contains(&query) {
                            if sec == section {
                                this.scroll_handle.scroll_to_top_of_item(child_ix);
                                break;
                            }
                            child_ix += 1;
                        }
                    }
                }
                cx.notify();
            }))
            .child(label)
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.search_input.read(cx).value().trim().to_lowercase();
        let state = self.store.read(cx);
        let settings = state.settings.clone();
        let recording = state.recording_shortcut;
        let stats = state.db_stats();

        let show = |sec: SettingsSection| -> bool {
            if query.is_empty() {
                return true;
            }
            SECTION_KEYWORDS
                .iter()
                .find(|(s, _)| *s == sec)
                .is_some_and(|(_, kw)| kw.contains(&query))
        };

        let store_theme = self.store.clone();
        let store_auto_conn = self.store.clone();
        let store_auto_term = self.store.clone();
        let store_save_ssh = self.store.clone();
        let store_reset_all = self.store.clone();
        let port_in = self.ssh_port_input.clone();
        let key_in = self.ssh_key_input.clone();
        let key_in_browse = self.ssh_key_input.clone();
        let store_browse = self.store.clone();

        div()
            .flex_1()
            .min_h_0()
            .size_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .items_center()
            .p(DesignTokens::PAGE_PADDING)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .max_w(DesignTokens::PAGE_MAX_WIDTH)
                    .flex()
                    .gap(DesignTokens::GAP_LG)
                    // Left fixed section navigation
                    .child(
                        div()
                            .id("settings-left-nav")
                            .w(DesignTokens::LABEL_COLUMN_WIDTH)
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                AppInput::new(&self.search_input)
                                    .prefix(
                                        Icon::new(IconName::Search)
                                            .xsmall()
                                            .text_color(cx.theme().muted_foreground),
                                    )
                                    .cleanable(true),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
                                    .pt_1()
                                    .child(self.nav_link(
                                        "sec-all",
                                        "All Settings",
                                        SettingsSection::All,
                                        cx,
                                    ))
                                    .child(self.nav_link(
                                        "sec-app",
                                        "Appearance",
                                        SettingsSection::Appearance,
                                        cx,
                                    ))
                                    .child(self.nav_link(
                                        "sec-exec",
                                        "Execution & Terminal",
                                        SettingsSection::Execution,
                                        cx,
                                    ))
                                    .child(self.nav_link(
                                        "sec-ssh",
                                        "SSH & Remote Defaults",
                                        SettingsSection::Ssh,
                                        cx,
                                    ))
                                    .child(self.nav_link(
                                        "sec-keys",
                                        "Keyboard Shortcuts",
                                        SettingsSection::Shortcuts,
                                        cx,
                                    ))
                                    .child(self.nav_link(
                                        "sec-db",
                                        "Storage",
                                        SettingsSection::Storage,
                                        cx,
                                    ))
                                    .child(self.nav_link(
                                        "sec-about",
                                        "About Servolio",
                                        SettingsSection::About,
                                        cx,
                                    )),
                            ),
                    )
                    // Right scrollable settings cards
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .relative()
                            .child(
                                div()
                                    .id("settings-scroll")
                                    .flex_1()
                                    .min_h_0()
                                    .w_full()
                                    .pr_3()
                                    .track_scroll(&self.scroll_handle)
                                    .overflow_y_scroll()
                                    .flex()
                                    .flex_col()
                                    .gap(DesignTokens::GAP_MD)
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .flex()
                                            .flex_col()
                                            .gap_0p5()
                                            .pb_1()
                                            .child(
                                                div()
                                                    .text_lg()
                                                    .font_weight(gpui::FontWeight::BOLD)
                                                    .text_color(cx.theme().foreground)
                                                    .child("Settings"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child("Customize appearance, execution defaults, SSH presets, keyboard shortcuts, and storage."),
                                            ),
                                    )
                                    .when(show(SettingsSection::Appearance), |el| {
                                        el.child(
                                            Self::settings_card(cx)
                                                .child(Self::settings_card_header(
                                                    "Appearance",
                                                    "Choose how Servolio looks across all screens.",
                                                    None,
                                                    cx,
                                                ))
                                                .child(Self::setting_row(
                                                "Theme",
                                                "Use light, dark, or follow your system preference.",
                                                div()
                                                    .p_0p5()
                                                    .rounded(DesignTokens::RADIUS_MD)
                                                    .bg(studio_palette(cx).surface_low)
                                                    .border_1()
                                                    .border_color(cx.theme().border)
                                                    .flex()
                                                    .items_center()
                                                    .gap_0p5()
                                                    .children(
                                                        [
                                                            (ThemePreference::Light, IconName::Sun),
                                                            (ThemePreference::Dark, IconName::Moon),
                                                            (ThemePreference::System, IconName::Contrast),
                                                        ]
                                                        .into_iter()
                                                        .map(|(pref, ic)| {
                                                            let st = store_theme.clone();
                                                            let btn = AppButton::new((
                                                                "theme-pref",
                                                                pref as usize,
                                                            ))
                                                            .icon(ic)
                                                            .label(pref.label())
                                                            .tooltip(format!("Use {} theme", pref.label()))
                                                            .sm();
                                                            if settings.theme == pref {
                                                                btn.primary()
                                                            } else {
                                                                btn.ghost()
                                                            }
                                                            .on_click(move |_, window, cx| {
                                                                st.update(cx, |s, cx| {
                                                                    s.update_theme(
                                                                        pref, window, cx,
                                                                    );
                                                                });
                                                            })
                                                        }),
                                                    ),
                                                cx,
                                            ))
                                        .child(Self::setting_row(
                                            "Show command search bar",
                                            "Display the quick command search bar in the sidebar.",
                                            {
                                                let enabled = settings.show_command_bar;
                                                let store_cmd_bar = self.store.clone();
                                                AppToggle::new("show-command-bar-pill")
                                                    .checked(enabled)
                                                    .on_click(move |_, window, cx| {
                                                        store_cmd_bar.update(cx, |s, cx| {
                                                            s.settings.show_command_bar = !enabled;
                                                            s.save_settings(window, cx);
                                                        });
                                                    })
                                            },
                                            cx,
                                        )),
                                    )
                                },
                            )
                            .when(show(SettingsSection::Execution), |el| {
                                el.child(
                                    Self::settings_card(cx)
                                        .child(Self::settings_card_header(
                                            "Execution & Terminal",
                                            "Defaults for quick commands and terminal output behavior.",
                                            None,
                                            cx,
                                        ))
                                        .child(Self::setting_row(
                                            "Auto-open terminal on quick run",
                                            "Automatically expand the bottom terminal when running a quick command.",
                                            {
                                                let enabled = settings.auto_open_terminal;
                                                AppToggle::new("auto-open-term-pill")
                                                    .checked(enabled)
                                                    .on_click(move |_, window, cx| {
                                                        store_auto_term.update(cx, |s, cx| {
                                                            s.settings.auto_open_terminal =
                                                                !enabled;
                                                            s.save_settings(window, cx);
                                                        });
                                                    })
                                            },
                                            cx,
                                        )),
                                )
                            })
                            .when(show(SettingsSection::Ssh), |el| {
                                el.child(
                                    Self::settings_card(cx)
                                        .child(Self::settings_card_header(
                                            "SSH & Remote Defaults",
                                            "Pre-fill new remote machines and control startup connection behavior.",
                                            Some(
                                                AppButton::new("save-ssh-prefs")
                                                    .outline()
                                                    .sm()
                                                    .label("Save")
                                                    .tooltip("Save SSH preferences")
                                                    .on_click(move |_, window, cx| {
                                                        let port = port_in
                                                            .read(cx)
                                                            .value()
                                                            .trim()
                                                            .parse::<u16>()
                                                            .unwrap_or(22);
                                                        let key = key_in
                                                            .read(cx)
                                                            .value()
                                                            .trim()
                                                            .to_string();
                                                        store_save_ssh.update(cx, |s, cx| {
                                                            s.settings.default_ssh_port = port;
                                                            s.settings.default_ssh_key = key;
                                                            s.save_settings(window, cx);
                                                        });
                                                    })
                                                    .into_any_element(),
                                            ),
                                            cx,
                                        ))
                                            .child(Self::setting_row(
                                                "Default SSH port",
                                                "Used when adding a new remote machine.",
                                                div()
                                                    .w(px(88.0))
                                                    .font_family(cx.theme().mono_font_family.clone())
                                                    .child(AppInput::new(&self.ssh_port_input)),
                                                cx,
                                            ))
                                            .child(Self::setting_row(
                                                "Default identity file",
                                                "Optional private key path pre-filled for new remote hosts.",
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .child(
                                                        div()
                                                            .w(DesignTokens::LABEL_COLUMN_WIDTH)
                                                            .font_family(
                                                                cx.theme().mono_font_family.clone(),
                                                            )
                                                            .child(
                                                                AppInput::new(&self.ssh_key_input)
                                                                    .small(),
                                                            ),
                                                    )
                                                    .child(
                                                        AppButton::new("browse-ssh-key")
                                                            .outline()
                                                            .sm()
                                                            .label("Browse...")
                                                            .tooltip("Browse for SSH private key")
                                                            .on_click(move |_, window, cx| {
                                                                let receiver = cx.prompt_for_paths(
                                                                    PathPromptOptions {
                                                                        files: true,
                                                                        directories: false,
                                                                        multiple: false,
                                                                        prompt: Some(
                                                                            "Select SSH Identity File"
                                                                                .into(),
                                                                        ),
                                                                    },
                                                                );
                                                                let key_in_b =
                                                                    key_in_browse.clone();
                                                                let st_b = store_browse.clone();
                                                                window
                                                                    .spawn(cx, async move |cx| {
                                                                        if let Ok(Ok(Some(paths))) =
                                                                            receiver.await
                                                                        {
                                                                            if let Some(p) = paths
                                                                                .into_iter()
                                                                                .next()
                                                                            {
                                                                                let s = p
                                                                                    .to_string_lossy()
                                                                                    .to_string();
                                                                                let _ = cx.update(
                                                                                    |window, cx| {
                                                                                        key_in_b
                                                                                            .update(
                                                                                                cx,
                                                                                                |inp,
                                                                                                 cx| {
                                                                                                    inp.set_value(
                                                                                                        s.clone(),
                                                                                                        window,
                                                                                                        cx,
                                                                                                    );
                                                                                                },
                                                                                            );
                                                                                        st_b.update(
                                                                                            cx,
                                                                                            |st,
                                                                                             cx| {
                                                                                                st.settings
                                                                                                    .default_ssh_key =
                                                                                                    s;
                                                                                                st.save_settings(
                                                                                                    window,
                                                                                                    cx,
                                                                                                );
                                                                                            },
                                                                                        );
                                                                                    },
                                                                                );
                                                                            }
                                                                        }
                                                                    })
                                                                    .detach();
                                                            }),
                                                    ),
                                                cx,
                                            ))
                                            .child(Self::setting_row(
                                                "Auto-connect remote machines on startup",
                                                "Automatically connect saved SSH machines when Servolio launches.",
                                                {
                                                    let enabled = settings.auto_connect_remote;
                                                    AppToggle::new("auto-conn-pill")
                                                        .checked(enabled)
                                                        .on_click(move |_, window, cx| {
                                                            store_auto_conn.update(cx, |s, cx| {
                                                                s.settings.auto_connect_remote =
                                                                    !enabled;
                                                                s.save_settings(window, cx);
                                                            });
                                                        })
                                                },
                                                cx,
                                            )),
                                    )
                                })
                            .when(show(SettingsSection::Shortcuts), |el| {
                                el.child(
                                    Self::settings_card(cx)
                                        .child(Self::settings_card_header(
                                            "Keyboard Shortcuts",
                                            "Click a shortcut to record a new key combination.",
                                            Some(
                                                AppButton::new("reset-all-shortcuts")
                                                    .outline()
                                                    .sm()
                                                    .label("Reset all")
                                                    .tooltip("Reset all keyboard shortcuts to defaults")
                                                    .on_click(move |_, window, cx| {
                                                        let s_rst = store_reset_all.clone();
                                                        open_confirm_dialog(
                                                            "Reset All Keyboard Shortcuts?",
                                                            "Are you sure you want to reset all keyboard shortcuts back to their default bindings?",
                                                            "Reset All",
                                                            true,
                                                            move |_, window, cx| {
                                                                s_rst.update(cx, |s, cx| {
                                                                    s.settings.reset_all_shortcuts();
                                                                    s.recording_shortcut = None;
                                                                    s.save_settings(window, cx);
                                                                });
                                                            },
                                                            window,
                                                            cx,
                                                        );
                                                    })
                                                    .into_any_element(),
                                            ),
                                            cx,
                                        ))
                                            .children(ShortcutAction::all().iter().map(
                                                |&action| {
                                                    let binding = settings.shortcut_for(action);
                                                    let is_recording = recording == Some(action);
                                                    let store_rec = self.store.clone();
                                                    let store_rst = self.store.clone();

                                                    Self::setting_row(
                                                        action.label(),
                                                        "Click to record a new shortcut",
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap_1p5()
                                                            .child({
                                                                let btn = AppButton::new((
                                                                    "rec-sc",
                                                                    action as usize,
                                                                ))
                                                                .xsmall()
                                                                .tooltip("Click to record a new keyboard shortcut")
                                                                .label(if is_recording {
                                                                    "Press keys...".to_string()
                                                                } else {
                                                                    binding
                                                                });
                                                                if is_recording {
                                                                    btn.primary()
                                                                } else {
                                                                    btn.outline()
                                                                }
                                                                .on_click(move |_, _, cx| {
                                                                    store_rec.update(cx, |s, cx| {
                                                                        s.recording_shortcut =
                                                                            if is_recording {
                                                                                None
                                                                            } else {
                                                                                Some(action)
                                                                            };
                                                                        cx.notify();
                                                                    });
                                                                })
                                                            })
                                                            .child(
                                                                AppButton::new((
                                                                    "rst-sc",
                                                                    action as usize,
                                                                ))
                                                                .ghost()
                                                                .xsmall()
                                                                .tooltip("Reset shortcut to default")
                                                                .label("Reset")
                                                                .on_click(move |_, window, cx| {
                                                                    store_rst.update(cx, |s, cx| {
                                                                        s.settings
                                                                            .reset_shortcut(action);
                                                                        s.save_settings(window, cx);
                                                                    });
                                                                }),
                                                            ),
                                                        cx,
                                                    )
                                                },
                                            )),
                                    )
                                })
                            .when(show(SettingsSection::Storage), |el| {
                                el.child(
                                    Self::settings_card(cx)
                                        .child(Self::settings_card_header(
                                            "Storage",
                                            "Local SQLite database storing machines, projects, and commands.",
                                            None,
                                            cx,
                                        ))
                                        .child(Self::setting_row(
                                            "Database file",
                                            "Location on disk",
                                            mono_text(stats.path.clone(), cx)
                                                .text_xs()
                                                .text_color(cx.theme().muted_foreground)
                                                .max_w(px(360.0))
                                                .truncate(),
                                            cx,
                                        ))
                                        .child(Self::setting_row(
                                            "Records & size",
                                            "Current local database footprint",
                                            mono_text(
                                                format!(
                                                    "{} KB · {} machines · {} projects · {} commands",
                                                    (stats.size_bytes + 1023) / 1024,
                                                    stats.machine_count,
                                                    stats.application_count,
                                                    stats.command_count
                                                ),
                                                cx,
                                            )
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground),
                                            cx,
                                        )),
                                )
                            })
                            .when(show(SettingsSection::About), |el| {
                                el.child(
                                    surface_card(cx)
                                        .flex_shrink_0()
                                        .px_5()
                                        .py_4()
                                        .rounded(DesignTokens::RADIUS_LG)
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_4()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_3()
                                                .child(
                                                    img(APP_ICON_PATH)
                                                        .size(DesignTokens::AVATAR_SIZE),
                                                )
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .gap_0p5()
                                                        .child(
                                                            div()
                                                                .text_sm()
                                                                .font_weight(
                                                                    gpui::FontWeight::SEMIBOLD,
                                                                )
                                                                .text_color(
                                                                    cx.theme().foreground,
                                                                )
                                                                .child("About Servolio"),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(
                                                                    cx.theme().muted_foreground,
                                                                )
                                                                .child("Compact desktop interface for local and remote machines, projects, and commands."),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            mono_text(concat!("v", env!("CARGO_PKG_VERSION")), cx)
                                                .text_xs()
                                                .text_color(cx.theme().muted_foreground),
                                        ),
                                )
                            })
                            .child(div().flex_shrink_0().h(px(260.0))),
                            )
                            .child(
                                div().absolute().inset_0().child(
                                    Scrollbar::vertical(&self.scroll_handle)
                                        .id("settings-scrollbar")
                                        .viewport_from_layout(),
                                ),
                            ),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{AppRoute, ServolioShell};
    use gpui::{Modifiers, TestAppContext, VisualTestContext, size};
    use gpui_kit::component::Root;

    #[gpui::test]
    fn test_settings_fixed_left_nav_and_section_scrolling(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
        });

        let mut shell_entity = None;
        let window = cx.open_window(size(px(1200.0), px(780.0)), |window, cx| {
            let shell = cx.new(|cx| ServolioShell::new(window, cx));
            shell.update(cx, |s, cx| {
                s.store.update(cx, |st, cx| {
                    st.navigate(AppRoute::Settings, cx);
                });
            });
            shell_entity = Some(shell.clone());
            Root::new(shell, window, cx)
        });

        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        vcx.run_until_parked();

        let shell = shell_entity.unwrap();
        let settings_page = vcx.update(|_, cx| shell.read(cx).settings_page.clone());

        let (initial_offset, max_offset, child_count) = vcx.update(|_, cx| {
            let page = settings_page.read(cx);
            (
                page.scroll_handle.offset(),
                page.scroll_handle.max_offset(),
                page.scroll_handle.children_count(),
            )
        });

        println!(
            "Settings scroll initial_offset={:?}, max_offset={:?}, child_count={}",
            initial_offset, max_offset, child_count
        );

        assert_eq!(initial_offset.y, px(0.0));
        assert!(
            max_offset.y > px(300.0),
            "Expected settings content to overflow vertically, got max_offset={:?}",
            max_offset
        );
        // Header + 6 section cards + bottom spacer = 8 children
        assert_eq!(child_count, 8);

        let nav_all_initial = vcx.debug_bounds("sec-all").expect("sec-all bounds");
        let nav_ssh_initial = vcx.debug_bounds("sec-ssh").expect("sec-ssh bounds");
        let nav_about_initial = vcx.debug_bounds("sec-about").expect("sec-about bounds");

        // Click "SSH & Remote Defaults" in the left menu
        vcx.simulate_click(nav_ssh_initial.center(), Modifiers::none());
        vcx.run_until_parked();

        let ssh_offset = vcx.update(|_, cx| settings_page.read(cx).scroll_handle.offset());
        println!("After clicking SSH: offset={:?}", ssh_offset);
        assert!(
            ssh_offset.y < px(-150.0),
            "Expected clicking SSH to scroll down, got offset={:?}",
            ssh_offset
        );

        // Verify left menu did NOT move at all!
        let nav_all_after_ssh = vcx
            .debug_bounds("sec-all")
            .expect("sec-all bounds after scroll");
        let nav_about_after_ssh = vcx
            .debug_bounds("sec-about")
            .expect("sec-about bounds after scroll");
        assert_eq!(nav_all_initial.origin.y, nav_all_after_ssh.origin.y);
        assert_eq!(nav_about_initial.origin.y, nav_about_after_ssh.origin.y);

        // Click "About Servolio" in the left menu
        vcx.simulate_click(nav_about_initial.center(), Modifiers::none());
        vcx.run_until_parked();

        let about_offset = vcx.update(|_, cx| settings_page.read(cx).scroll_handle.offset());
        println!("After clicking About: offset={:?}", about_offset);
        assert!(
            about_offset.y < ssh_offset.y,
            "Expected clicking About to scroll further down than SSH ({:?} vs {:?})",
            about_offset,
            ssh_offset
        );

        // Left menu still fixed!
        assert_eq!(
            nav_all_initial.origin.y,
            vcx.debug_bounds("sec-all").unwrap().origin.y
        );

        // Click "All Settings" to scroll back to top
        vcx.simulate_click(nav_all_initial.center(), Modifiers::none());
        vcx.run_until_parked();

        let top_offset = vcx.update(|_, cx| settings_page.read(cx).scroll_handle.offset());
        assert_eq!(top_offset.y, px(0.0));
    }
}
