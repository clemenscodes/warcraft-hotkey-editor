use super::model::SubjectUnitModel;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent};

pub(super) struct SubjectUnitPresentation {
    pub(super) icon_src: Option<String>,
    pub(super) icon_alt: String,
    pub(super) onclick: EventHandler<MouseEvent>,
}

pub(super) fn use_subject_unit(props: &SubjectUnitModel) -> SubjectUnitPresentation {
    let unit_id = props.unit_id;
    let icon_src = props.icon_url.clone();
    let icon_alt = props.name.clone();
    let view_navigation = use_view_navigation();
    let onclick = EventHandler::new(move |_event: MouseEvent| view_navigation.open_unit(unit_id));
    SubjectUnitPresentation {
        icon_src,
        icon_alt,
        onclick,
    }
}
