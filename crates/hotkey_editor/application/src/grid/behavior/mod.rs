use crate::slot::CardContext;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum GridBehavior {
    #[default]
    CommandCard,
    ResearchMenu,
    AlternateForm,
}

impl Layer for GridBehavior {
    type Layer = ApplicationLayer;
}

impl GridBehavior {
    pub fn card_context(&self) -> CardContext {
        match self {
            Self::CommandCard | Self::AlternateForm => CardContext::CommandCard,
            Self::ResearchMenu => CardContext::ResearchMenu,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_research_menu_has_a_context_of_its_own() {
        let behaviors = [
            GridBehavior::CommandCard,
            GridBehavior::AlternateForm,
            GridBehavior::ResearchMenu,
        ];

        let card_contexts = behaviors.map(|behavior| behavior.card_context());

        let expectation = [
            CardContext::CommandCard,
            CardContext::CommandCard,
            CardContext::ResearchMenu,
        ];
        assert_eq!(card_contexts, expectation);
    }
}
