use katana_ui_core::widget::molecules::{
    CloseableTab, CloseableTabId, CloseableTabStrip, CloseableTabStripAction,
    CloseableTabStripEvent, TabGroup,
};

fn tab(id: &str, label: &str) -> CloseableTab {
    CloseableTab::new(id, label).dirty(true)
}

fn remaining_ids(strip: &CloseableTabStrip) -> Vec<&str> {
    strip
        .options()
        .tabs
        .iter()
        .map(|tab| tab.id.as_str())
        .collect()
}

#[test]
fn stale_confirmation_after_pin_is_rejected_without_history_or_event() {
    let mut strip = CloseableTabStrip::new("Tabs").tab(tab("draft", "Draft"));
    assert_eq!(
        vec![CloseableTabStripEvent::TabCloseRequested {
            tab_id: "draft".into(),
        }],
        strip.apply_action(CloseableTabStripAction::CloseTab {
            tab_id: "draft".into(),
        })
    );
    strip.apply_action(CloseableTabStripAction::PinTab {
        tab_id: "draft".into(),
    });
    assert!(
        strip
            .apply_action(CloseableTabStripAction::ConfirmClose {
                tab_id: "draft".into(),
            })
            .is_empty()
    );
    assert_eq!(vec!["draft"], remaining_ids(&strip));
    assert!(strip.state().recently_closed_tabs.is_empty());
}

#[test]
fn close_all_tracks_each_dirty_request_and_allows_individual_decisions() {
    let mut strip = CloseableTabStrip::new("Tabs")
        .tab(tab("first", "First"))
        .tab(tab("second", "Second"));
    assert_eq!(
        vec![
            CloseableTabStripEvent::TabCloseRequested {
                tab_id: "first".into(),
            },
            CloseableTabStripEvent::TabCloseRequested {
                tab_id: "second".into(),
            },
        ],
        strip.apply_action(CloseableTabStripAction::CloseAll)
    );
    assert_eq!(
        vec![CloseableTabId::from("first"), "second".into()],
        strip.pending_close_confirmations()
    );
    assert_eq!(
        vec![CloseableTabStripEvent::TabClosed {
            tab_id: "first".into(),
        }],
        strip.apply_action(CloseableTabStripAction::ConfirmClose {
            tab_id: "first".into(),
        })
    );
    assert!(
        strip
            .apply_action(CloseableTabStripAction::CancelClose {
                tab_id: "second".into(),
            })
            .is_empty()
    );
    assert_eq!(vec!["second"], remaining_ids(&strip));
    assert_eq!(1, strip.state().recently_closed_tabs.len());
}

#[test]
fn legacy_single_pending_confirmation_survives_serde_restore() -> serde_json::Result<()> {
    let mut strip = CloseableTabStrip::new("Tabs").tab(tab("draft", "Draft"));
    strip.apply_action(CloseableTabStripAction::CloseTab {
        tab_id: "draft".into(),
    });
    let encoded = serde_json::to_value(&strip)?;
    let mut restored: CloseableTabStrip = serde_json::from_value(encoded)?;

    assert_eq!(
        vec![CloseableTabId::from("draft")],
        restored.pending_close_confirmations()
    );
    assert_eq!(
        vec![CloseableTabStripEvent::TabClosed {
            tab_id: "draft".into(),
        }],
        restored.apply_action(CloseableTabStripAction::ConfirmClose {
            tab_id: "draft".into(),
        })
    );
    Ok(())
}

#[test]
fn grouped_dirty_tabs_share_the_same_individual_confirmation_contract() {
    let mut strip = CloseableTabStrip::new("Tabs")
        .group(TabGroup::new("docs", "Docs"))
        .tab(tab("one", "One").group_id("docs"))
        .tab(tab("two", "Two").group_id("docs"));
    let requested = strip.apply_action(CloseableTabStripAction::CloseGroup {
        group_id: "docs".into(),
    });
    assert_eq!(2, requested.len());
    assert!(
        requested
            .iter()
            .all(|event| matches!(event, CloseableTabStripEvent::TabCloseRequested { .. }))
    );
    strip.apply_action(CloseableTabStripAction::ConfirmClose {
        tab_id: "one".into(),
    });
    strip.apply_action(CloseableTabStripAction::CancelClose {
        tab_id: "two".into(),
    });
    assert_eq!(remaining_ids(&strip), ["two"]);
    assert_eq!(1, strip.options().groups.len());
    assert!(strip.pending_close_confirmations().is_empty());
}

#[test]
fn replies_are_consumed_once_and_canceling_latest_preserves_earlier() -> serde_json::Result<()> {
    use CloseableTabStripAction as A;
    let mut strip = CloseableTabStrip::new("Tabs")
        .tab(tab("selected", "Selected"))
        .tab(tab("other", "Other"))
        .tab(tab("pin", "Pinned").pinned(true))
        .active_tab_id("selected");
    assert_eq!(strip.apply_action(A::CloseAll).len(), 2);
    assert!(strip.apply_action(A::CloseAll).is_empty());
    let mut strip: CloseableTabStrip = serde_json::from_str(&serde_json::to_string(&strip)?)?;
    assert!(
        strip
            .apply_action(A::CloseTab {
                tab_id: "selected".into()
            })
            .is_empty()
    );
    strip.apply_action(A::CancelClose {
        tab_id: "other".into(),
    });
    assert_eq!(strip.state().pending_close_confirm, Some("selected".into()));
    assert!(
        strip
            .apply_action(A::ConfirmClose {
                tab_id: "other".into()
            })
            .is_empty()
    );
    assert_eq!(strip.state().active_tab_id, Some("selected".into()));
    assert!(strip.state().recently_closed_tabs.is_empty());
    let confirm = A::ConfirmClose {
        tab_id: "selected".into(),
    };
    assert_eq!(strip.apply_action(confirm.clone()).len(), 1);
    assert!(strip.apply_action(confirm).is_empty());
    assert_eq!(strip.state().recently_closed_tabs.len(), 1);
    assert_eq!(remaining_ids(&strip), ["pin", "other"]);
    Ok(())
}
