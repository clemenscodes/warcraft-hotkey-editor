use crate::coordinate::column::ColumnError;
use crate::coordinate::row::RowError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
use std::num::ParseIntError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoordinateError {
    Separator,
    Index { error: ParseIntError },
    Column { error: ColumnError },
    Row { error: RowError },
}

impl Layer for CoordinateError {
    type Layer = ApplicationLayer;
}

impl From<ParseIntError> for CoordinateError {
    fn from(error: ParseIntError) -> Self {
        Self::Index { error }
    }
}

impl From<ColumnError> for CoordinateError {
    fn from(error: ColumnError) -> Self {
        Self::Column { error }
    }
}

impl From<RowError> for CoordinateError {
    fn from(error: RowError) -> Self {
        Self::Row { error }
    }
}

impl fmt::Display for CoordinateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Separator => {
                formatter.write_str("no comma separates the column of the coordinate from its row")
            }
            Self::Index { error } => {
                write!(
                    formatter,
                    "an index of the coordinate is no integer: {error}"
                )
            }
            Self::Column { error } => write!(formatter, "{error}"),
            Self::Row { error } => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for CoordinateError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn an_absent_separator_reads_as_the_absence_of_the_comma() {
        let error = CoordinateError::Separator;

        let text = error.to_string();

        let expectation = "no comma separates the column of the coordinate from its row";
        assert_eq!(text, expectation);
    }

    #[test]
    fn the_error_of_an_axis_reads_as_that_error() {
        let column_error = CoordinateError::from(ColumnError::from(4));
        let row_error = CoordinateError::from(RowError::from(3));

        let texts = [column_error.to_string(), row_error.to_string()];

        assert_eq!(texts, ["the grid has no column 4", "the grid has no row 3"]);
    }
}
