use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum CardContext {
    #[default]
    CommandCard,
    ResearchMenu,
}

impl Layer for CardContext {
    type Layer = ApplicationLayer;
}
