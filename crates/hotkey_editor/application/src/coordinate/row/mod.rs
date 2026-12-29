mod error;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use error::RowError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum Row {
    #[default]
    Top,
    Middle,
    Bottom,
}

impl Layer for Row {
    type Layer = ApplicationLayer;
}

impl From<Row> for u8 {
    fn from(row: Row) -> Self {
        match row {
            Row::Top => 0,
            Row::Middle => 1,
            Row::Bottom => 2,
        }
    }
}

impl From<Row> for usize {
    fn from(row: Row) -> Self {
        let index = u8::from(row);
        Self::from(index)
    }
}

impl TryFrom<u8> for Row {
    type Error = RowError;

    fn try_from(index: u8) -> Result<Self, Self::Error> {
        match index {
            0 => Ok(Self::Top),
            1 => Ok(Self::Middle),
            2 => Ok(Self::Bottom),
            _ => Err(RowError::from(index)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_index_makes_the_row_of_that_index() {
        let indexes: [u8; 3] = [0, 1, 2];

        let rows = indexes.map(Row::try_from);

        assert_eq!(rows, [Ok(Row::Top), Ok(Row::Middle), Ok(Row::Bottom)]);
    }

    #[test]
    fn every_row_converts_into_its_index() {
        let rows = [Row::Top, Row::Middle, Row::Bottom];

        let indexes = rows.map(usize::from);

        assert_eq!(indexes, [0, 1, 2]);
    }

    #[test]
    fn an_index_beyond_the_grid_is_an_error() {
        let index = 3;

        let row = Row::try_from(index);

        assert_eq!(row, Err(RowError::from(3)));
    }
}
