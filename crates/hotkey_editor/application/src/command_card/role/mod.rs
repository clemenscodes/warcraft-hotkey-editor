use crate::slot::CardContext;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum GridRole {
    #[default]
    MainCommand,
    BuildMenu,
    UprootedForm,
    HeroSkillTree,
}

impl Layer for GridRole {
    type Layer = ApplicationLayer;
}

impl GridRole {
    pub fn card_context(&self) -> CardContext {
        match self {
            Self::MainCommand | Self::BuildMenu | Self::UprootedForm => CardContext::CommandCard,
            Self::HeroSkillTree => CardContext::ResearchMenu,
        }
    }
}

impl fmt::Display for GridRole {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::MainCommand => "main command",
            Self::BuildMenu => "build menu",
            Self::UprootedForm => "uprooted",
            Self::HeroSkillTree => "research",
        };
        write!(formatter, "{label}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_role_has_a_context_and_a_label() {
        let grid_roles = [
            GridRole::MainCommand,
            GridRole::BuildMenu,
            GridRole::UprootedForm,
            GridRole::HeroSkillTree,
        ];

        let texts = grid_roles.map(|grid_role| grid_role.to_string());

        assert_eq!(
            texts,
            ["main command", "build menu", "uprooted", "research"]
        );
        let contexts = grid_roles.map(|grid_role| grid_role.card_context());
        assert_eq!(contexts[3], CardContext::ResearchMenu);
        assert_eq!(contexts[..3], [CardContext::CommandCard; 3]);
    }
}
