use crate::entities::{CommandScope, ExecutionStatus, MachineStatus, ProjectType};
use crate::shared::theme::{DesignTokens, studio_palette};
use gpui::{App, IntoElement, ParentElement, Styled, div, px};

pub fn machine_status_badge(status: &MachineStatus, cx: &App) -> impl IntoElement {
    let pal = studio_palette(cx);
    let (label, dot, fg, bg) = match status {
        MachineStatus::Online => (
            "Online",
            pal.success,
            pal.on_success_container,
            pal.success_container,
        ),
        MachineStatus::Offline => (
            "Offline",
            pal.outline,
            pal.on_surface_variant,
            pal.surface_container,
        ),
        MachineStatus::Connecting => (
            "Connecting",
            pal.warning,
            pal.on_warning_container,
            pal.warning_container,
        ),
        MachineStatus::Error(_) => (
            "Error",
            pal.error,
            pal.on_error_container,
            pal.error_container,
        ),
    };

    div()
        .px_2p5()
        .py(px(3.0))
        .rounded(DesignTokens::RADIUS_PILL)
        .bg(bg)
        .flex()
        .items_center()
        .gap_1p5()
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(fg)
        .child(div().size(px(6.0)).rounded_full().bg(dot))
        .child(label)
}

pub fn execution_status_badge(status: ExecutionStatus, cx: &App) -> impl IntoElement {
    let pal = studio_palette(cx);
    let (dot, fg, bg) = match status {
        ExecutionStatus::Running => (pal.success, pal.on_success_container, pal.success_container),
        ExecutionStatus::Success => (pal.success, pal.on_surface_variant, pal.surface_container),
        ExecutionStatus::Failed | ExecutionStatus::Error => {
            (pal.error, pal.on_error_container, pal.error_container)
        }
        ExecutionStatus::Stopped => (pal.outline, pal.on_surface_variant, pal.surface_container),
        ExecutionStatus::Timeout => {
            (pal.warning, pal.on_warning_container, pal.warning_container)
        }
    };

    div()
        .px_2p5()
        .py(px(2.0))
        .rounded(DesignTokens::RADIUS_PILL)
        .bg(bg)
        .flex()
        .items_center()
        .gap_1p5()
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(fg)
        .child(div().size(px(6.0)).rounded_full().bg(dot))
        .child(status.label())
}

pub fn stack_badge(project_type: ProjectType, cx: &App) -> impl IntoElement {
    let pal = studio_palette(cx);
    div()
        .px_2()
        .py(px(2.0))
        .rounded(DesignTokens::RADIUS_SM)
        .bg(pal.surface_container)
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(pal.on_surface_variant)
        .child(project_type.label().to_uppercase())
}

pub fn scope_badge(scope: CommandScope, cx: &App) -> impl IntoElement {
    let pal = studio_palette(cx);
    div()
        .px_2()
        .py(px(2.0))
        .rounded(DesignTokens::RADIUS_SM)
        .bg(pal.surface_container)
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(pal.on_surface_variant)
        .child(scope.label())
}
