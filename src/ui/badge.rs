use crate::entities::{CommandScope, ExecutionStatus, MachineStatus, ProjectType};
use crate::shared::theme::DesignTokens;
use gpui::{App, IntoElement, ParentElement, Styled, div, px};
use gpui_kit::assets::IconName;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};

pub fn machine_status_badge(status: &MachineStatus, cx: &App) -> impl IntoElement {
    let (label, icon, fg, bg, border) = match status {
        MachineStatus::Online => (
            "Online",
            IconName::CircleCheck,
            cx.theme().success,
            cx.theme().success.opacity(0.10),
            cx.theme().success.opacity(0.28),
        ),
        MachineStatus::Offline => (
            "Offline",
            IconName::Ban,
            cx.theme().muted_foreground,
            cx.theme().muted,
            cx.theme().border,
        ),
        MachineStatus::Connecting => (
            "Connecting",
            IconName::Loader,
            cx.theme().warning,
            cx.theme().warning.opacity(0.10),
            cx.theme().warning.opacity(0.28),
        ),
        MachineStatus::Error(_) => (
            "Error",
            IconName::CircleX,
            cx.theme().danger,
            cx.theme().danger.opacity(0.10),
            cx.theme().danger.opacity(0.28),
        ),
    };

    div()
        .px_2p5()
        .py(px(3.0))
        .rounded(DesignTokens::RADIUS_PILL)
        .bg(bg)
        .border_1()
        .border_color(border)
        .flex()
        .items_center()
        .gap_1()
        .text_xs()
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(fg)
        .child(Icon::new(icon).xsmall().text_color(fg))
        .child(label)
}

pub fn execution_status_badge(status: ExecutionStatus, cx: &App) -> impl IntoElement {
    let (icon, fg, bg, border) = match status {
        ExecutionStatus::Running => (
            IconName::Loader,
            cx.theme().info,
            cx.theme().info.opacity(0.10),
            cx.theme().info.opacity(0.28),
        ),
        ExecutionStatus::Success => (
            IconName::CircleCheck,
            cx.theme().success,
            cx.theme().success.opacity(0.10),
            cx.theme().success.opacity(0.28),
        ),
        ExecutionStatus::Failed | ExecutionStatus::Error => (
            IconName::CircleX,
            cx.theme().danger,
            cx.theme().danger.opacity(0.10),
            cx.theme().danger.opacity(0.28),
        ),
        ExecutionStatus::Stopped => (
            IconName::Ban,
            cx.theme().muted_foreground,
            cx.theme().muted,
            cx.theme().border,
        ),
        ExecutionStatus::Timeout => (
            IconName::LoaderCircle,
            cx.theme().warning,
            cx.theme().warning.opacity(0.10),
            cx.theme().warning.opacity(0.28),
        ),
    };

    div()
        .px_2()
        .py(DesignTokens::PILL_PADDING_Y)
        .rounded(DesignTokens::RADIUS_PILL)
        .bg(bg)
        .border_1()
        .border_color(border)
        .flex()
        .items_center()
        .gap_1()
        .text_xs()
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(fg)
        .child(Icon::new(icon).xsmall().text_color(fg))
        .child(status.label())
}

pub fn stack_badge(project_type: ProjectType, cx: &App) -> impl IntoElement {
    div()
        .px_2()
        .py(DesignTokens::PILL_PADDING_Y)
        .rounded(DesignTokens::RADIUS_SM)
        .bg(cx.theme().muted)
        .border_1()
        .border_color(cx.theme().border)
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(cx.theme().foreground)
        .child(project_type.label().to_uppercase())
}

pub fn scope_badge(scope: CommandScope, cx: &App) -> impl IntoElement {
    div()
        .px_2()
        .py(DesignTokens::PILL_PADDING_Y)
        .rounded(DesignTokens::RADIUS_PILL)
        .bg(cx.theme().muted)
        .text_xs()
        .text_color(cx.theme().muted_foreground)
        .child(scope.label())
}
