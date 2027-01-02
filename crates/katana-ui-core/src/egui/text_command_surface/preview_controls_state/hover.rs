use super::{HoverCard, HoverCardAction, PreviewPanelState};
use std::time::Duration;

pub(super) fn update(
    state: &mut PreviewPanelState,
    hovered: Option<String>,
    inside_panel: bool,
    time: f64,
    initial_delay: u16,
    adjacent_delay: Option<u16>,
) -> Option<Duration> {
    let now = Duration::from_secs_f64(time.max(0.0));
    if hovered.as_ref() != state.suppressed.as_ref() {
        state.suppressed = None;
    }
    let changed = hovered != state.hovered_key;
    let adjacent = adjacent_delay.is_some()
        && state.open_key.is_some()
        && hovered.is_some()
        && (changed || state.pending_hover_deadline.is_some());
    let delay = if adjacent {
        adjacent_delay.unwrap_or(initial_delay)
    } else {
        initial_delay
    };
    advance_card(state, &hovered, changed, now, delay, inside_panel);
    if !state.panel.state().pinned {
        if state.hover.is_open()
            && state.suppressed.is_none()
            && let Some(key) = hovered.as_ref()
        {
            state.open(key.clone(), false);
        } else if !state.hover.is_open() && !inside_panel && !adjacent {
            state.open_key = None;
        }
    }
    (!state.panel.state().pinned
        && !inside_panel
        && hovered.is_some()
        && state.suppressed.is_none()
        && !state.hover.is_open())
    .then(|| {
        Duration::from_millis(
            state
                .pending_hover_deadline
                .map(|deadline| {
                    deadline
                        .saturating_sub(now)
                        .as_nanos()
                        .div_ceil(Duration::from_millis(1).as_nanos()) as u64
                })
                .unwrap_or(u64::from(delay)),
        )
    })
    .filter(|remaining| !remaining.is_zero())
}

fn advance_card(
    state: &mut PreviewPanelState,
    hovered: &Option<String>,
    changed: bool,
    now: Duration,
    delay: u16,
    inside_panel: bool,
) {
    if changed {
        state.pending_hover_deadline = hovered
            .is_some()
            .then(|| now + Duration::from_millis(u64::from(delay)));
        state.hovered_key.clone_from(hovered);
        state.hover = HoverCard::new("preview outline").open_delay_ms(delay);
        if hovered.is_some() {
            state
                .hover
                .apply_hover_card_action(HoverCardAction::AnchorPointerEntered);
        }
    }
    if inside_panel {
        state
            .hover
            .apply_hover_card_action(HoverCardAction::CardPointerEntered);
    } else if hovered.is_none() {
        state
            .hover
            .apply_hover_card_action(HoverCardAction::AnchorPointerLeft);
    } else {
        let reached = state
            .pending_hover_deadline
            .is_some_and(|deadline| now >= deadline);
        state
            .hover
            .apply_hover_card_action(HoverCardAction::TimerElapsed(if reached {
                delay
            } else {
                0
            }));
    }
}
