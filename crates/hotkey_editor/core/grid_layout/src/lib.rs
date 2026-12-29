#![no_std]

extern crate alloc;

pub mod error;
pub mod identity;

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::str::FromStr;
use domain_driven_design_application::aggregate_root::AggregateRoot;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use error::GridLayoutError;
use identity::GridLayoutIdentity;

const DEFAULT_LETTERS: [char; GridLayout::CELL_COUNT] = [
    'Q', 'W', 'E', 'R', 'A', 'S', 'D', 'F', 'Z', 'X', 'C', 'V',
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct GridLayout {
    identity: GridLayoutIdentity,
    letters: [char; Self::CELL_COUNT],
}

impl Layer for GridLayout {
    type Layer = DomainLayer;
}

impl Entity for GridLayout {
    type Identity = GridLayoutIdentity;

    fn identity(&self) -> &Self::Identity {
        &self.identity
    }
}

impl AggregateRoot for GridLayout {}

impl GridLayout {
    pub const COLUMN_COUNT: usize = 4;
    pub const ROW_COUNT: usize = 3;
    pub const CELL_COUNT: usize = Self::COLUMN_COUNT * Self::ROW_COUNT;

    pub fn letters(&self) -> &[char; Self::CELL_COUNT] {
        &self.letters
    }

    pub fn swap_letters(self, source_index: usize, target_index: usize) -> Self {
        let mut letters = self.letters;
        letters.swap(source_index, target_index);
        Self { letters, ..self }
    }

    pub fn assign_letter(self, cell_index: usize, letter: char) -> Self {
        let displaced_letter = self.letters[cell_index];
        let mut letters = self.letters.map(|cell_letter| {
            if cell_letter == letter {
                displaced_letter
            } else {
                cell_letter
            }
        });
        letters[cell_index] = letter;
        Self { letters, ..self }
    }
}

impl From<[char; GridLayout::CELL_COUNT]> for GridLayout {
    fn from(letters: [char; Self::CELL_COUNT]) -> Self {
        let identity = GridLayoutIdentity;
        Self { identity, letters }
    }
}

impl Default for GridLayout {
    fn default() -> Self {
        Self::from(DEFAULT_LETTERS)
    }
}

impl FromStr for GridLayout {
    type Err = GridLayoutError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let characters = text.trim().chars();
        let letters = characters.map(|character| {
            if character.is_ascii_alphabetic() {
                Ok(character.to_ascii_uppercase())
            } else {
                Err(GridLayoutError::from(character))
            }
        });
        let letters: Vec<char> = letters.collect::<Result<_, _>>()?;
        <[char; Self::CELL_COUNT]>::try_from(letters)
            .map(Self::from)
            .map_err(|letters| GridLayoutError::from(letters.len()))
    }
}

impl fmt::Display for GridLayout {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = String::from_iter(self.letters);
        formatter.write_str(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn the_default_layout_is_the_aggregate_root_of_its_identity() {
        let grid_layout = GridLayout::default();

        assert_eq!(grid_layout.identity(), &GridLayoutIdentity);
        assert_eq!(grid_layout.to_string(), "QWERASDFZXCV");
        assert_eq!(grid_layout.letters().len(), GridLayout::CELL_COUNT);
    }

    #[test]
    fn a_layout_survives_its_text() {
        let grid_layout = " twerasdfzxcv\n".parse::<GridLayout>();

        let text = grid_layout.map(|grid_layout| grid_layout.to_string());

        assert_eq!(text.as_deref(), Ok("TWERASDFZXCV"));
    }

    #[test]
    fn a_text_of_no_layout_is_an_error() {
        let errors = ["QWE", "QWERASDFZXC1", "QWERASDFZXCVB"].map(str::parse::<GridLayout>);

        let expectation = [
            Err(GridLayoutError::from(3)),
            Err(GridLayoutError::from('1')),
            Err(GridLayoutError::from(13)),
        ];
        assert_eq!(errors, expectation);
    }

    #[test]
    fn two_cells_swap_their_letters() {
        let grid_layout = GridLayout::default().swap_letters(0, 11);

        assert_eq!(grid_layout.to_string(), "VWERASDFZXCQ");
    }

    #[test]
    fn a_letter_of_another_cell_takes_the_position_of_the_displaced_one() {
        let grid_layout = GridLayout::default();

        let layouts = [('V', 0), ('T', 0), ('Q', 0)]
            .map(|(letter, cell_index)| grid_layout.assign_letter(cell_index, letter));

        let texts = layouts.map(|layout| layout.to_string());
        assert_eq!(texts, ["VWERASDFZXCQ", "TWERASDFZXCV", "QWERASDFZXCV"]);
    }
}
