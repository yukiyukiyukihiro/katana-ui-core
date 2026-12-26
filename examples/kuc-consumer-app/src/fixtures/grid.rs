use super::Fixtures;
use katana_ui_core::widget::molecules::{
    GenericGrid, GridCoordinate, GridTrackSizeProvider, GridViewport,
};

const GRID_ROWS: usize = 1_000;
const GRID_COLUMNS: usize = 100;
const GRID_ROW_HEIGHT: u32 = 24;
const GRID_COLUMN_WIDTH: u32 = 96;
const GRID_VIEWPORT_WIDTH: u32 = 480;
const GRID_VIEWPORT_HEIGHT: u32 = 240;
const GRID_SCROLL_X: u32 = 192;
const GRID_OVERSCAN_ROWS: usize = 2;
const GRID_OVERSCAN_COLUMNS: usize = 1;
const GRID_FROZEN_ROWS: usize = 1;
const GRID_FROZEN_COLUMNS: usize = 1;
const GRID_ACTIVE_ROW: usize = 10;
const GRID_ACTIVE_COLUMN: usize = 2;

impl Fixtures {
    pub(crate) fn data_grid() -> GenericGrid {
        GenericGrid::new("Large data grid", GRID_ROWS, GRID_COLUMNS)
            .row_tracks(GridTrackSizeProvider::fixed(GRID_ROW_HEIGHT))
            .column_tracks(GridTrackSizeProvider::fixed(GRID_COLUMN_WIDTH))
            .viewport(
                GridViewport::new(GRID_VIEWPORT_WIDTH, GRID_VIEWPORT_HEIGHT)
                    .scroll(GRID_SCROLL_X, GRID_VIEWPORT_HEIGHT),
            )
            .overscan(GRID_OVERSCAN_ROWS, GRID_OVERSCAN_COLUMNS)
            .frozen(GRID_FROZEN_ROWS, GRID_FROZEN_COLUMNS)
            .active_cell(GridCoordinate::new(GRID_ACTIVE_ROW, GRID_ACTIVE_COLUMN))
    }
}
