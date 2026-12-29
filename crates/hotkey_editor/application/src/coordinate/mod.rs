pub mod column;
mod error;
pub mod row;

pub use column::Column;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use error::CoordinateError;
pub use row::Row;
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Coordinate {
    column: Column,
    row: Row,
}

impl Layer for Coordinate {
    type Layer = ApplicationLayer;
}

impl Coordinate {
    pub fn column(&self) -> Column {
        self.column
    }

    pub fn row(&self) -> Row {
        self.row
    }
}

impl From<(Column, Row)> for Coordinate {
    fn from((column, row): (Column, Row)) -> Self {
        Self { column, row }
    }
}

impl FromStr for Coordinate {
    type Err = CoordinateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (column_text, row_text) = text.split_once(',').ok_or(CoordinateError::Separator)?;
        let column_index: u8 = column_text.trim().parse()?;
        let row_index: u8 = row_text.trim().parse()?;
        let column = Column::try_from(column_index)?;
        let row = Row::try_from(row_index)?;
        Ok(Self { column, row })
    }
}

impl fmt::Display for Coordinate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let column_index = u8::from(self.column);
        let row_index = u8::from(self.row);
        write!(formatter, "{column_index},{row_index}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coordinate::column::ColumnError;
    use crate::coordinate::row::RowError;
    use std::string::String;
    use std::string::ToString;

    #[test]
    fn a_coordinate_contains_its_column_and_its_row() {
        let column = Column::RightEdge;
        let row = Row::Middle;

        let coordinate = Coordinate::from((column, row));

        assert_eq!(coordinate.column(), Column::RightEdge);
        assert_eq!(coordinate.row(), Row::Middle);
    }

    #[test]
    fn a_coordinate_is_made_of_the_text_it_reads_as() {
        let coordinate = Coordinate::from((Column::RightEdge, Row::Middle));

        let text = coordinate.to_string();

        assert_eq!(text, "3,1");
        assert_eq!(text.parse(), Ok(coordinate));
    }

    #[test]
    fn a_text_with_spaces_around_its_indices_makes_a_coordinate() {
        let text = " 0 , 2 ";

        let coordinate = Coordinate::from_str(text);

        assert_eq!(
            coordinate,
            Ok(Coordinate::from((Column::LeftEdge, Row::Bottom)))
        );
    }

    #[test]
    fn a_text_without_a_comma_is_an_error() {
        let text = "3";

        let coordinate = Coordinate::from_str(text);

        assert_eq!(coordinate, Err(CoordinateError::Separator));
    }

    #[test]
    fn an_index_that_is_no_integer_is_an_error() {
        let texts = ["x,1", "3,x", "3,1,0"];

        let errors = texts
            .map(|text| Coordinate::from_str(text).map_err(|error| error.to_string()));

        let expectation = "an index of the coordinate is no integer: invalid digit found in string";
        assert_eq!(errors, [(); 3].map(|()| Err(String::from(expectation))));
    }

    #[test]
    fn an_index_beyond_the_grid_is_an_error() {
        let texts = ["4,1", "3,3"];

        let coordinates = texts.map(Coordinate::from_str);

        let column_error = CoordinateError::from(ColumnError::from(4));
        let row_error = CoordinateError::from(RowError::from(3));
        assert_eq!(coordinates, [Err(column_error), Err(row_error)]);
    }
}
