use super::Body;
use crate::components::app::components::shell::components::collisions_page::presentation::{
    HotkeyUnitView, IslandView, UnitPositionUnitView,
};
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq, Default)]
pub struct BodyView {
    pub content: ContentModel,
}

impl Layer for BodyView {
    type Layer = PresentationLayer;
}

impl View for BodyView {}

impl Region for BodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let content = self.content.clone();
        rsx! {
            Body {
                content,
            }
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct PositionsPane {
    islands: Vec<IslandView>,
}

impl From<Vec<IslandView>> for PositionsPane {
    fn from(islands: Vec<IslandView>) -> Self {
        Self { islands }
    }
}

impl PositionsPane {
    pub fn islands(&self) -> &[IslandView] {
        &self.islands
    }
}

#[derive(Clone, PartialEq)]
pub struct HotkeysPane {
    units: Vec<HotkeyUnitView>,
}

impl From<Vec<HotkeyUnitView>> for HotkeysPane {
    fn from(units: Vec<HotkeyUnitView>) -> Self {
        Self { units }
    }
}

impl HotkeysPane {
    pub fn units(&self) -> &[HotkeyUnitView] {
        &self.units
    }
}

#[derive(Clone, PartialEq)]
pub struct UnitPositionsPane {
    units: Vec<UnitPositionUnitView>,
}

impl From<Vec<UnitPositionUnitView>> for UnitPositionsPane {
    fn from(units: Vec<UnitPositionUnitView>) -> Self {
        Self { units }
    }
}

impl UnitPositionsPane {
    pub fn units(&self) -> &[UnitPositionUnitView] {
        &self.units
    }
}

#[derive(Clone, PartialEq, Default)]
pub enum ContentModel {
    #[default]
    Clear,
    Positions(Box<PositionsPane>),
    Hotkeys(Box<HotkeysPane>),
    UnitPositions(Box<UnitPositionsPane>),
}
