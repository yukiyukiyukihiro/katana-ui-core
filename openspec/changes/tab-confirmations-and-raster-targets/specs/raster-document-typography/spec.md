## ADDED Requirements

### Requirement: Table spans follow cell layout

The raster host SHALL preserve source span boundaries and share the same visible cell lines for painting and link activation.

#### Scenario: Styled linked text in a table

- **WHEN** a cell contains a link, inline code or an ordinary or current search highlight
- **THEN** the style applies to its source range without painting adjacent cells or grid lines
- **AND** only visible portions of the displayed link activate its own target after alignment, wrapping, resizing, scrolling and scaling
- **AND** plain tables and paragraph links keep their existing behavior
