## ADDED Requirements

### Requirement: Independent pending closes

A tab strip SHALL keep each outstanding dirty close request until its own decision or invalidation and SHALL check eligibility again before removal.

#### Scenario: Mixed decisions

- **WHEN** single, bulk or group actions request multiple dirty closes
- **THEN** each ID can be confirmed or cancelled independently
- **AND** a reply after pinning, cancellation or consumption cannot close the tab or add history

### Requirement: Hover and pinned controls

An opt-in tab surface SHALL expose a stable, separately named trailing action for a hovered closeable tab or a pinned tab without requiring egui.

#### Scenario: Moving across a tab

- **WHEN** the pointer moves from a tab body onto its close action
- **THEN** that action stays visible until exit and has a disjoint hit region
- **AND** pinned tabs expose unpin continuously and non-closeable unpinned tabs never expose close

#### Scenario: Reflow during pointer capture

- **WHEN** layout, clipping, scrolling or raster scale changes between press and release
- **THEN** only a release on the same visible operation and tab activates it once
- **AND** a trailing activation does not select the tab
