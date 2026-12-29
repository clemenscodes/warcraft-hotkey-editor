use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ColumnError {
    index: u8,
}

impl Layer for ColumnError {
    type Layer = ApplicationLayer;
}

impl From<u8> for ColumnError {
    fn from(index: u8) -> Self {
        Self { index }
    }
}

impl fmt::Display for ColumnError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "the grid has no column {}", self.index)
    }
}

impl std::error::Error for ColumnError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn the_error_names_the_index() {
        let error = ColumnError::from(7);

        let text = error.to_string();

        assert_eq!(text, "the grid has no column 7");
    }
}
