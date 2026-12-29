use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct ArmorFigure {
    figure: f32,
}

impl Layer for ArmorFigure {
    type Layer = ApplicationLayer;
}

impl ReadModel for ArmorFigure {}

impl ArmorFigure {
    pub fn figure(&self) -> f32 {
        self.figure
    }
}

impl From<f32> for ArmorFigure {
    fn from(figure: f32) -> Self {
        Self { figure }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_armor_has_its_figure() {
        let statistic = ArmorFigure::from(2.5);

        assert_eq!(statistic.figure(), 2.5);
    }
}
