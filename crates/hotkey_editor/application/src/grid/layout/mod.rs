pub mod error;
mod repository;
mod selection;
mod service;

pub use repository::LayoutRepository;
pub use selection::LayoutSelection;
pub use service::LayoutService;

use crate::coordinate::{Column, Coordinate, Row};
use crate::key::letter::Letter;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use error::GridLayoutError;
use hotkey_editor_core_grid_layout as core_layout;
use std::fmt;
use std::str::FromStr;

const COLUMNS: [Column; GridLayout::COLUMN_COUNT] = [
    Column::LeftEdge,
    Column::LeftCenter,
    Column::RightCenter,
    Column::RightEdge,
];
const ROWS: [Row; GridLayout::ROW_COUNT] = [Row::Top, Row::Middle, Row::Bottom];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct GridLayout {
    content: core_layout::GridLayout,
}

impl Layer for GridLayout {
    type Layer = ApplicationLayer;
}

impl GridLayout {
    pub const COLUMN_COUNT: usize = core_layout::GridLayout::COLUMN_COUNT;
    pub const ROW_COUNT: usize = core_layout::GridLayout::ROW_COUNT;
    pub const CELL_COUNT: usize = core_layout::GridLayout::CELL_COUNT;

    pub fn resolve_coordinates() -> impl Iterator<Item = Coordinate> {
        ROWS.into_iter()
            .flat_map(|row| COLUMNS.map(|column| Coordinate::from((column, row))))
    }

    pub fn letter(&self, coordinate: Coordinate) -> Letter {
        let character = self.content.letters()[Self::compute_index(coordinate)];
        Letter::try_from(character).expect("a layout contains letters alone")
    }

    pub fn maybe_coordinate(&self, letter: Letter) -> Option<Coordinate> {
        Self::resolve_coordinates().find(|coordinate| self.letter(*coordinate) == letter)
    }

    pub fn swap_letters(self, source: Coordinate, target: Coordinate) -> Self {
        let source_index = Self::compute_index(source);
        let target_index = Self::compute_index(target);
        let content = self.content.swap_letters(source_index, target_index);
        Self { content }
    }

    pub fn assign_letter(self, coordinate: Coordinate, letter: Letter) -> Self {
        let cell_index = Self::compute_index(coordinate);
        let content = self.content.assign_letter(cell_index, letter.character());
        Self { content }
    }

    fn compute_index(coordinate: Coordinate) -> usize {
        let row_index = usize::from(coordinate.row());
        let column_index = usize::from(coordinate.column());
        row_index * Self::COLUMN_COUNT + column_index
    }
}

impl FromStr for GridLayout {
    type Err = GridLayoutError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let content = text.parse::<core_layout::GridLayout>()?;
        Ok(Self { content })
    }
}

impl fmt::Display for GridLayout {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cell_has_the_letter_of_its_position_in_the_text() {
        let grid_layout = GridLayout::default();

        let letters = GridLayout::resolve_coordinates()
            .map(|coordinate| grid_layout.letter(coordinate));

        let text = String::from_iter(letters.map(|letter| letter.character()));
        assert_eq!(text, "QWERASDFZXCV");
        assert_eq!(grid_layout.to_string(), text);
        assert_eq!(text.parse::<GridLayout>(), Ok(grid_layout));
    }

    #[test]
    fn a_letter_names_its_cell() {
        let letters = ['V', 'T'].map(|character| Letter::try_from(character).unwrap());

        let coordinates = letters.map(|letter| GridLayout::default().maybe_coordinate(letter));

        let coordinate = Coordinate::from((Column::RightEdge, Row::Bottom));
        assert_eq!(coordinates, [Some(coordinate), None]);
    }

    #[test]
    fn a_cell_changes_its_letter() {
        let source = Coordinate::from((Column::LeftEdge, Row::Top));
        let target = Coordinate::from((Column::RightEdge, Row::Bottom));
        let letter = Letter::try_from('T').unwrap();

        let swap_expectation = GridLayout::default().swap_letters(source, target);
        let letter_expectation = GridLayout::default().assign_letter(source, letter);

        assert_eq!(swap_expectation.to_string(), "VWERASDFZXCQ");
        assert_eq!(letter_expectation.to_string(), "TWERASDFZXCV");
    }

    #[test]
    fn a_text_of_no_layout_is_an_error() {
        let outcome = "QWE".parse::<GridLayout>();

        let text = outcome.map_err(|error| error.to_string());

        let expectation = "a layout has a letter for each of its twelve cells and not 3";
        assert_eq!(text, Err(String::from(expectation)));
    }
}
