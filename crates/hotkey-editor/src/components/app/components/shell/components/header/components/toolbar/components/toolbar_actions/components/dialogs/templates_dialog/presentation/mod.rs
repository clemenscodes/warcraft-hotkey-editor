use super::components::templates_dialog_body::components::template_card::TemplateCardView;
use super::model::TemplatesDialogModel;
use crate::services::announcer::context::use_announcer;
use crate::services::customkeys::context::{use_custom_keys_service, use_upload_status};
use crate::services::customkeys::upload_status::UploadStatus;
use crate::services::game_reference::use_game_reference;
use dioxus::prelude::ReadableExt;
use dioxus::prelude::{Callback, EventHandler, WritableExt, use_hook};
use domain_driven_design_core::command::SynchronousCommandHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;
use keybind_application::template::gallery::TemplateGallery;
use keybind_infrastructure_template_catalog_memory::TemplateCatalog;
use toast_application::announcement::Announcement;
use toast_application::announcement::lifetime::Lifetime;
use toast_application::announcement::status::Status;

pub(super) struct TemplatesDialogPresentation {
    pub(super) open: bool,
    pub(super) on_open_change: Callback<bool>,
    pub(super) cards: Vec<TemplateCardView>,
}

impl Layer for TemplatesDialogPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for TemplatesDialogPresentation {
    type Model = TemplatesDialogModel;
}

pub(super) fn use_templates_dialog(props: &TemplatesDialogModel) -> TemplatesDialogPresentation {
    let game_reference = use_game_reference();
    let custom_keys_service = use_custom_keys_service();
    let mut upload_status = use_upload_status();
    let open = props.open;
    let on_open_change = props.on_open_change;
    let announcer = use_announcer();
    let resolved_templates = use_hook(|| {
        let catalog = game_reference.peek().catalog().clone();
        let template_catalog = TemplateCatalog::from(());
        let gallery = TemplateGallery::from((catalog, template_catalog));
        let Ok(previews) = gallery.try_resolve_previews();
        previews
    });
    let cards: Vec<TemplateCardView> = resolved_templates
        .iter()
        .map(|preview| {
            let template = preview.template();
            let name = template.name().to_string();
            let description = template.description().to_string();
            let template_content = template.text().to_owned();
            let toast_name = name.clone();
            let resolved_template = preview.clone();
            let on_close = props.on_open_change;
            let on_apply = EventHandler::new(move |()| {
                let outcome = custom_keys_service.import_overlay(&template_content);
                let binding_count = outcome.ability_count();
                let command_count = outcome.command_count();
                let status = UploadStatus::Loaded {
                    binding_count,
                    command_count,
                };
                upload_status.set(status);
                let summary = format!(
                    "{binding_count} ability bindings, {command_count} command bindings loaded",
                );
                let title = format!("{toast_name} applied");
                let announcement = Announcement::from((
                    Status::Success,
                    title,
                    Some(summary),
                    Lifetime::default(),
                ));
                announcer.dispatch_command(announcement);
                on_close.call(false);
            });
            TemplateCardView {
                name,
                description,
                template: resolved_template,
                on_apply,
            }
        })
        .collect();
    TemplatesDialogPresentation {
        open,
        on_open_change,
        cards,
    }
}
