use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::query::Query;
use warcraft_keybinds::CascadePlan;
use warcraft_keybinds::CustomKeys;

pub struct ResolutionPreviewQuery;

impl ResolutionPreviewQuery {
    pub fn answer(&self, custom_keys: Option<&CustomKeys>) -> CascadePlan {
        let default_keys = CustomKeys::default();
        let keys = custom_keys.unwrap_or(&default_keys);
        keys.preview_resolve()
    }
}

impl Layer for ResolutionPreviewQuery {
    type Layer = ApplicationLayer;
}

impl Query for ResolutionPreviewQuery {
    type Output = CascadePlan;
}

#[cfg(test)]
mod tests {
    use super::ResolutionPreviewQuery;

    #[test]
    fn an_empty_document_previews_an_empty_plan() {
        let query = ResolutionPreviewQuery;
        let plan = query.answer(None);
        assert_eq!(plan.move_count(), 0);
    }
}
