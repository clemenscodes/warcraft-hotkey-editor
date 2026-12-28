use super::model::ResolveSectionTabModel;
use crate::components::app::components::shell::components::resolve_page::presentation::MoveCategory;
use dioxus::prelude::use_memo;

pub(super) fn use_resolve_section_tab(props: &ResolveSectionTabModel) -> MoveCategory {
    let label = props.label.clone();
    let category_memo = use_memo(move || {
        let icon = MoveCategory::parse_title(&label);
        icon.unwrap_or(MoveCategory::Fight)
    });
    category_memo()
}
