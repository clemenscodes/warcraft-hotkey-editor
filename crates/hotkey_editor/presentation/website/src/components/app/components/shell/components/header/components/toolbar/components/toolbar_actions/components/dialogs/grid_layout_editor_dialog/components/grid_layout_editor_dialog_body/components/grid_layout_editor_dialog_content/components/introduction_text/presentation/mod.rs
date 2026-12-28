use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::grid_layout_editor_dialog::data::INTRODUCTION_LINES;

pub(super) struct LayoutIntroductionLineView {
    pub(super) line: String,
}

pub(super) fn compose_introduction_lines() -> Vec<LayoutIntroductionLineView> {
    INTRODUCTION_LINES
        .iter()
        .map(|&line| {
            let line = line.to_string();
            LayoutIntroductionLineView { line }
        })
        .collect()
}
