use super::super::super::super::super::presentation::{IslandAbilityData, IslandUnitData};
use super::IslandConflictPanelBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Clone, PartialEq)]
pub struct IslandConflictCardData {
    pub(crate) unit: IslandUnitData,
    pub(crate) own_ability: IslandAbilityData,
    pub(crate) shared_ability: IslandAbilityData,
}

#[derive(Props, Clone, PartialEq, Default)]
pub struct IslandConflictPanelBodyView {
    pub(crate) cards: Vec<IslandConflictCardData>,
}

impl Layer for IslandConflictPanelBodyView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictPanelBodyView {}

impl Region for IslandConflictPanelBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let cards = self.cards.clone();
        rsx! {
            IslandConflictPanelBody {
                cards,
            }
        }
    }
}
