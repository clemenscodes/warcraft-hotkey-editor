use super::model::FilledIslandDetailModel;
use crate::components::app::components::shell::components::collisions_page::presentation::ConflictView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::coordinate::Coordinate;

pub struct FilledIslandDetailPresentation {
    pub(super) coordinate: Coordinate,
    pub(super) count: usize,
    pub(super) conflicts: Vec<ConflictView>,
}

impl From<&FilledIslandDetailModel> for FilledIslandDetailPresentation {
    fn from(model: &FilledIslandDetailModel) -> Self {
        let island = &model.island;
        let coordinate = island.coordinate();
        let count = island.collision_count();
        let conflicts = island.conflicts().to_vec();
        Self {
            coordinate,
            count,
            conflicts,
        }
    }
}

impl Layer for FilledIslandDetailPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for FilledIslandDetailPresentation {
    type Model = FilledIslandDetailModel;
}
