mod error;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use error::ColumnError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum Column {
    #[default]
    LeftEdge,
    LeftCenter,
    RightCenter,
    RightEdge,
}

impl Layer for Column {
    type Layer = ApplicationLayer;
}

impl From<Column> for u8 {
    fn from(column: Column) -> Self {
        match column {
            Column::LeftEdge => 0,
            Column::LeftCenter => 1,
            Column::RightCenter => 2,
            Column::RightEdge => 3,
        }
    }
}

impl From<Column> for usize {
    fn from(column: Column) -> Self {
        let index = u8::from(column);
        Self::from(index)
    }
}

impl TryFrom<u8> for Column {
    type Error = ColumnError;

    fn try_from(index: u8) -> Result<Self, Self::Error> {
        match index {
            0 => Ok(Self::LeftEdge),
            1 => Ok(Self::LeftCenter),
            2 => Ok(Self::RightCenter),
            3 => Ok(Self::RightEdge),
            _ => Err(ColumnError::from(index)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_index_makes_the_column_of_that_index() {
        let indexes: [u8; 4] = [0, 1, 2, 3];

        let columns = indexes.map(Column::try_from);

        assert_eq!(
            columns,
            [
                Ok(Column::LeftEdge),
                Ok(Column::LeftCenter),
                Ok(Column::RightCenter),
                Ok(Column::RightEdge)
            ]
        );
    }

    #[test]
    fn every_column_converts_into_its_index() {
        let columns = [
            Column::LeftEdge,
            Column::LeftCenter,
            Column::RightCenter,
            Column::RightEdge,
        ];

        let indexes = columns.map(usize::from);

        assert_eq!(indexes, [0, 1, 2, 3]);
    }

    #[test]
    fn an_index_beyond_the_grid_is_an_error() {
        let index = 4;

        let column = Column::try_from(index);

        assert_eq!(column, Err(ColumnError::from(4)));
    }
}
