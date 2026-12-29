use hotkey_editor_application::coordinate::Coordinate;
use hotkey_editor_application::hotkey::HotkeyToken;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DraggingSlot {
    grid_identity: &'static str,
    coordinate: Coordinate,
}

impl From<(&'static str, Coordinate)> for DraggingSlot {
    fn from((grid_identity, coordinate): (&'static str, Coordinate)) -> Self {
        Self {
            grid_identity,
            coordinate,
        }
    }
}

impl DraggingSlot {
    pub fn grid_identity(&self) -> &'static str {
        self.grid_identity
    }

    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DropTargetTile {
    grid_identity: &'static str,
    coordinate: Coordinate,
}

impl From<(&'static str, Coordinate)> for DropTargetTile {
    fn from((grid_identity, coordinate): (&'static str, Coordinate)) -> Self {
        Self {
            grid_identity,
            coordinate,
        }
    }
}

impl DropTargetTile {
    pub fn grid_identity(&self) -> &'static str {
        self.grid_identity
    }

    pub fn coordinate(&self) -> Coordinate {
        self.coordinate
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct DragFollowerVisual {
    icon_source: String,
    label_text: String,
    displayed_letter: HotkeyToken,
    passive_command_state: bool,
    command_cell_state: bool,
}

impl From<(String, String, HotkeyToken, bool, bool)> for DragFollowerVisual {
    fn from(
        (icon_source, label_text, displayed_letter, passive_command_state, command_cell_state): (
            String,
            String,
            HotkeyToken,
            bool,
            bool,
        ),
    ) -> Self {
        Self {
            icon_source,
            label_text,
            displayed_letter,
            passive_command_state,
            command_cell_state,
        }
    }
}

impl DragFollowerVisual {
    pub fn icon_source(&self) -> &str {
        &self.icon_source
    }

    pub fn label_text(&self) -> &str {
        &self.label_text
    }

    pub fn displayed_letter(&self) -> HotkeyToken {
        self.displayed_letter
    }

    pub fn passive_command_state(&self) -> bool {
        self.passive_command_state
    }

    pub fn command_cell_state(&self) -> bool {
        self.command_cell_state
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct DragFollower {
    visual: DragFollowerVisual,
    horizontal_click_offset: f64,
    vertical_click_offset: f64,
    cursor_horizontal_position: f64,
    cursor_vertical_position: f64,
    tile_width: f64,
    tile_height: f64,
}

impl From<(DragFollowerVisual, f64, f64, f64, f64, f64, f64)> for DragFollower {
    fn from(
        (
            visual,
            horizontal_click_offset,
            vertical_click_offset,
            cursor_horizontal_position,
            cursor_vertical_position,
            tile_width,
            tile_height,
        ): (DragFollowerVisual, f64, f64, f64, f64, f64, f64),
    ) -> Self {
        Self {
            visual,
            horizontal_click_offset,
            vertical_click_offset,
            cursor_horizontal_position,
            cursor_vertical_position,
            tile_width,
            tile_height,
        }
    }
}

impl DragFollower {
    pub fn visual(&self) -> &DragFollowerVisual {
        &self.visual
    }

    pub fn tile_width(&self) -> f64 {
        self.tile_width
    }

    pub fn tile_height(&self) -> f64 {
        self.tile_height
    }

    pub fn left_side(&self) -> f64 {
        self.cursor_horizontal_position - self.horizontal_click_offset
    }

    pub fn top(&self) -> f64 {
        self.cursor_vertical_position - self.vertical_click_offset
    }

    pub fn set_cursor_position(
        &mut self,
        cursor_horizontal_position: f64,
        cursor_vertical_position: f64,
    ) {
        self.cursor_horizontal_position = cursor_horizontal_position;
        self.cursor_vertical_position = cursor_vertical_position;
    }
}
