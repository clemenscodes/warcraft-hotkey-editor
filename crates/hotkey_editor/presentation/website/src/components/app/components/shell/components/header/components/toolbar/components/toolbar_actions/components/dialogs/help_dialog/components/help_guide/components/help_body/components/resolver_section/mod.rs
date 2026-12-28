pub mod components;
mod model;
mod view;

pub use view::ResolverSectionView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::components::help_guide::components::help_body::components::section_title::SectionTitle;
use components::help_glossary_columns::HelpGlossaryColumns;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ResolverSectionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ResolverSection(props: ResolverSectionView) -> Element {
    let model = ResolverSectionModel::from(&props);
    let columns = model.glossary;
    rsx! {
        section {
            class: CLASS,
            SectionTitle {
                title: "Glossary",
            }
            HelpGlossaryColumns {
                columns,
            }
        }
    }
}

assert_component!(ResolverSection);
