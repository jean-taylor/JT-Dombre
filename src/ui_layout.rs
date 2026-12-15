//! Fixed-coordinate layout primitives for Dombré's module editor.
//!
//! The important distinction from an automatic grid is that a cell's position
//! is derived only from its row and column. An empty cell still owns its space.

use nih_plug_egui::egui;

pub const UPPER_COLUMNS: usize = 5;
pub const UPPER_ROWS: usize = 4;
pub const UPPER_CELL_COUNT: usize = UPPER_COLUMNS * UPPER_ROWS;

/// Fixed footprint shared by every module renderer (logical egui points).
pub const MODULE_WIDTH: f32 = 280.0;
pub const MODULE_HEIGHT: f32 = 360.0;
pub const MODULE_HEADER_HEIGHT: f32 = 22.0;
pub const MODULE_GRID_HEIGHT: f32 = 250.0;

/// The lower module area is split into three permanent bays:
/// envelope 1, envelope 2, and the four-band EQ (or other vertical controls).
pub const LOWER_ZONE_COUNT: usize = 3;

/// Semantic control identifiers are deliberately separate from parameter
/// objects. A blueprint says *where* a control belongs; the UI renderer later
/// decides how that control is connected to a plugin parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlSlot {
    Level,
    SignalLevel,
    Attack,
    Release,
    Waveform,
    PulseWidth,
    FilterEnable,
    FilterMode,
    FilterCutoff,
    FilterResonance,
    FilterMix,
    Pan,
    Detune,
    Phase,
    Octave,
    ModSource,
    ModRate,
    ModAmount,
    ModDestination,
    SamplerStart,
    SamplerReverse,
    SamplerTranspose,
    SamplerPhaseInvert,
    Reserved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LowerBay {
    EnvelopeOne,
    EnvelopeTwo,
    FourBandEq,
    VerticalControls,
    Reserved,
}

/// One module's fixed assignment of controls to the 20 upper cells and three
/// lower bays. None means intentionally empty, not "available for packing".
#[derive(Debug, Clone, Copy)]
pub struct ModuleBlueprint {
    pub upper: [Option<ControlSlot>; UPPER_CELL_COUNT],
    pub lower: [LowerBay; LOWER_ZONE_COUNT],
}

impl ModuleBlueprint {
    pub const fn new(
        upper: [Option<ControlSlot>; UPPER_CELL_COUNT],
        lower: [LowerBay; LOWER_ZONE_COUNT],
    ) -> Self {
        Self { upper, lower }
    }

    pub const fn control_at(self, cell: GridCell) -> Option<ControlSlot> {
        match cell.index() {
            Some(index) => self.upper[index],
            None => None,
        }
    }

    pub const fn lower_at(self, zone: usize) -> Option<LowerBay> {
        if zone < LOWER_ZONE_COUNT {
            Some(self.lower[zone])
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridCell {
    pub row: usize,
    pub column: usize,
}

impl GridCell {
    pub const fn index(self) -> Option<usize> {
        if self.row < UPPER_ROWS && self.column < UPPER_COLUMNS {
            Some(self.row * UPPER_COLUMNS + self.column)
        } else {
            None
        }
    }

    pub const fn from_index(index: usize) -> Option<Self> {
        if index < UPPER_CELL_COUNT {
            Some(Self {
                row: index / UPPER_COLUMNS,
                column: index % UPPER_COLUMNS,
            })
        } else {
            None
        }
    }
}

/// Geometry for one module. The supplied rectangle is the complete module
/// footprint; header, upper grid, and lower bays are always reserved.
#[derive(Debug, Clone, Copy)]
pub struct ModuleGeometry {
    pub bounds: egui::Rect,
    pub header_height: f32,
    pub upper_height: f32,
    pub inner_gap: f32,
    pub cell_gap: egui::Vec2,
}

impl ModuleGeometry {
    pub fn upper_cell(self, cell: GridCell) -> Option<egui::Rect> {
        cell.index()?;

        let inner = self.inner_rect();
        let upper_top = inner.top() + self.header_height;
        let available_height = (inner.height() - self.header_height - self.inner_gap).max(0.0);
        let upper_height = self.upper_height.min(available_height);
        let upper = egui::Rect::from_min_size(
            egui::pos2(inner.left(), upper_top),
            egui::vec2(inner.width(), upper_height),
        );

        Some(split_grid(
            upper,
            UPPER_COLUMNS,
            UPPER_ROWS,
            self.cell_gap,
            cell.column,
            cell.row,
        ))
    }

    pub fn lower_zone(self, zone: usize) -> Option<egui::Rect> {
        if zone >= LOWER_ZONE_COUNT {
            return None;
        }

        let inner = self.inner_rect();
        let available_height = (inner.height() - self.header_height - self.inner_gap).max(0.0);
        let upper_height = self.upper_height.min(available_height);
        let lower_top = inner.top() + self.header_height + upper_height + self.inner_gap;
        let lower = egui::Rect::from_min_max(
            egui::pos2(inner.left(), lower_top),
            inner.max,
        );

        Some(split_grid(
            lower,
            LOWER_ZONE_COUNT,
            1,
            self.cell_gap,
            zone,
            0,
        ))
    }

    fn inner_rect(self) -> egui::Rect {
        self.bounds.shrink(self.inner_gap)
    }
}

fn split_grid(
    bounds: egui::Rect,
    columns: usize,
    rows: usize,
    gap: egui::Vec2,
    column: usize,
    row: usize,
) -> egui::Rect {
    let columns = columns.max(1) as f32;
    let rows = rows.max(1) as f32;

    let total_gap_x = gap.x * (columns - 1.0);
    let total_gap_y = gap.y * (rows - 1.0);
    let cell_width = (bounds.width() - total_gap_x) / columns;
    let cell_height = (bounds.height() - total_gap_y) / rows;

    let x = bounds.left() + column as f32 * (cell_width + gap.x);
    let y = bounds.top() + row as f32 * (cell_height + gap.y);

    egui::Rect::from_min_size(
        egui::pos2(x, y),
        egui::vec2(cell_width, cell_height),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upper_grid_indices_are_stable_row_major_coordinates() {
        assert_eq!(GridCell::from_index(0), Some(GridCell { row: 0, column: 0 }));
        assert_eq!(GridCell::from_index(4), Some(GridCell { row: 0, column: 4 }));
        assert_eq!(GridCell::from_index(5), Some(GridCell { row: 1, column: 0 }));
        assert_eq!(GridCell::from_index(19), Some(GridCell { row: 3, column: 4 }));
        assert_eq!(GridCell::from_index(20), None);
    }

    #[test]
    fn cell_coordinates_round_trip() {
        for index in 0..UPPER_CELL_COUNT {
            let cell = GridCell::from_index(index).unwrap();
            assert_eq!(cell.index(), Some(index));
        }
    }

    #[test]
    fn empty_blueprint_cells_remain_empty() {
        let blueprint = ModuleBlueprint::new(
            [None; UPPER_CELL_COUNT],
            [LowerBay::EnvelopeOne, LowerBay::EnvelopeTwo, LowerBay::FourBandEq],
        );

        assert_eq!(
            blueprint.control_at(GridCell { row: 0, column: 0 }),
            None
        );
        assert_eq!(blueprint.lower_at(2), Some(LowerBay::FourBandEq));
        assert_eq!(blueprint.lower_at(3), None);
    }

    #[test]
    fn module_geometry_keeps_grid_cells_inside_the_upper_area() {
        let geometry = ModuleGeometry {
            bounds: egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(500.0, 400.0),
            ),
            header_height: 30.0,
            upper_height: 240.0,
            inner_gap: 10.0,
            cell_gap: egui::vec2(4.0, 4.0),
        };

        let top_left = geometry
            .upper_cell(GridCell { row: 0, column: 0 })
            .unwrap();
        let bottom_right = geometry
            .upper_cell(GridCell { row: 3, column: 4 })
            .unwrap();

        assert!(top_left.left() < bottom_right.left());
        assert!(top_left.top() < bottom_right.top());
        assert!(bottom_right.right() <= geometry.bounds.right());
        assert!(bottom_right.bottom() <= geometry.bounds.bottom());
    }
}
