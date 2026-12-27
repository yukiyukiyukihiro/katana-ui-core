use super::{ScenarioContext, action_label, event_label, state_label};
use crate::visual::screen_state::StorybookScreenState;

#[test]
fn status_labels_distinguish_blocked_clicks_from_settings_changes() {
    for (action, event, action_text, event_text) in [
        (
            "button_press_blocked",
            "button_disabled_ignored",
            "blocked",
            "ignored",
        ),
        (
            "settings_option_changed",
            "button_settings_changed",
            "settings edit",
            "settings event",
        ),
    ] {
        let state = StorybookScreenState {
            last_action: action,
            last_event: event,
            state_label: "idle",
            ..Default::default()
        };
        let scenario = ScenarioContext::for_test("button", 0, &state);
        assert_eq!(action_label(scenario), action_text);
        assert_eq!(event_label(scenario), event_text);
        assert_eq!(state_label(scenario), "state idle");
    }
}
