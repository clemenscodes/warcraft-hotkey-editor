use super::model::SubjectUnitModel;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent};

pub(super) struct SubjectUnitPresentation {
    pub(super) icon_source: Option<String>,
    pub(super) icon_alternative: String,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

pub(super) fn use_subject_unit(props: &SubjectUnitModel) -> SubjectUnitPresentation {
    let unit_identity = props.unit_identity;
    let icon_source = props.icon_address.clone();
    let icon_alternative = props.name.clone();
    let view_navigation = use_view_navigation();
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        view_navigation.open_unit(unit_identity)
    });
    SubjectUnitPresentation {
        icon_source,
        icon_alternative,
        click_handler,
    }
}
