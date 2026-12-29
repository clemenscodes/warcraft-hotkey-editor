use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct RowError {
    index: u8,
}

impl Layer for RowError {
    type Layer = ApplicationLayer;
}

impl From<u8> for RowError {
    fn from(index: u8) -> Self {
        Self { index }
    }
}

impl fmt::Display for RowError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "the grid has no row {}", self.index)
    }
}

impl std::error::Error for RowError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn the_error_names_the_index() {
        let error = RowError::from(7);

        let text = error.to_string();

        assert_eq!(text, "the grid has no row 7");
    }
}
