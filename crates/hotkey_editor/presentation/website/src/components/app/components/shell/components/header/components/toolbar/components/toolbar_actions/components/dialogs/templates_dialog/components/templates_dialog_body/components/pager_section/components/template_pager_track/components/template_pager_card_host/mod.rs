mod model;
mod view;

pub use view::TemplatePagerCardHostView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::templates_dialog::components::templates_dialog_body::components::template_card::TemplateCard;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TemplatePagerCardHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TemplatePagerCardHost(props: TemplatePagerCardHostView) -> Element {
    let model = TemplatePagerCardHostModel::from(&props);
    let name = model.name;
    let description = model.description;
    let template = model.template;
    let adoption_handler = model.adoption_handler;
    rsx! {
        div {
            class: CLASS,
            TemplateCard {
                name,
                description,
                template,
                adoption_handler,
            }
        }
    }
}

assert_component!(TemplatePagerCardHost);
