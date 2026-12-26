use crate::render_model::UiRect;

use serde::Serialize;

pub(crate) mod projection;
use projection::AccessKitTextInputNode;

const LEDGER_ID: &str = "kuc.text-command.accesskit-evidence";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AccessKitTargetClass {
    TextSurfaceContextTarget,
    GlobalActionMenu,
    GlobalAction,
    TextInput,
    Toolbar,
    FloatingToolbar,
    DropdownTrigger,
    DropdownItem,
    SearchControl,
    ContextMenuItem,
    TabStripControl,
    StatusBarSegment,
    DiagnosticsScope,
    DiagnosticsSeverityFilter,
    DiagnosticsItem,
    DiagnosticsFix,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AccessKitEvidence {
    pub(crate) response_id: egui::Id,
    pub(crate) bounds: UiRect,
    pub(crate) label: String,
    pub(crate) disabled: bool,
    pub(crate) target_identity: String,
    pub(crate) target_class: AccessKitTargetClass,
}

impl AccessKitEvidence {
    pub(crate) fn document_response(entries: &[Self], surface: UiRect) -> Option<egui::Id> {
        /* WHY: 本文の応答はコンテキスト操作と共用する。検索欄や名前変更欄の入力先とは区別する。 */
        entries
            .iter()
            .find(|entry| {
                entry.target_class == AccessKitTargetClass::TextSurfaceContextTarget
                    && entry.bounds == surface
            })
            .map(|entry| entry.response_id)
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct AccessKitFrameEvidence {
    pub(crate) entries: Vec<AccessKitEvidence>,
    pub(crate) text_input_nodes: Vec<AccessKitTextInputNode>,
}

#[derive(Debug, Clone, Default)]
struct Ledger(AccessKitFrameEvidence);

pub(crate) struct AccessKitEvidenceLedger;

#[derive(Serialize)]
struct AccessKitEvidenceSnapshot<'a> {
    response_id: String,
    bounds: AccessKitBoundsSnapshot,
    label: &'a str,
    disabled: bool,
    target_class: &'static str,
}

#[derive(Serialize)]
struct AccessKitBoundsSnapshot {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

fn target_class_name(class: AccessKitTargetClass) -> &'static str {
    match class {
        AccessKitTargetClass::TextSurfaceContextTarget => "text-surface-context-target",
        AccessKitTargetClass::GlobalActionMenu => "global-action-menu",
        AccessKitTargetClass::GlobalAction => "global-action",
        AccessKitTargetClass::TextInput => "text-input",
        AccessKitTargetClass::Toolbar => "toolbar",
        AccessKitTargetClass::FloatingToolbar => "floating-toolbar",
        AccessKitTargetClass::DropdownTrigger => "dropdown-trigger",
        AccessKitTargetClass::DropdownItem => "dropdown-item",
        AccessKitTargetClass::SearchControl => "search-control",
        AccessKitTargetClass::ContextMenuItem => "context-menu-item",
        AccessKitTargetClass::TabStripControl => "tab-strip-control",
        AccessKitTargetClass::StatusBarSegment => "status-bar-segment",
        AccessKitTargetClass::DiagnosticsScope => "diagnostics-scope",
        AccessKitTargetClass::DiagnosticsSeverityFilter => "diagnostics-severity-filter",
        AccessKitTargetClass::DiagnosticsItem => "diagnostics-item",
        AccessKitTargetClass::DiagnosticsFix => "diagnostics-fix",
    }
}

#[cfg(test)]
#[path = "accesskit_frame/tests.rs"]
mod tests;

mod ledger;
