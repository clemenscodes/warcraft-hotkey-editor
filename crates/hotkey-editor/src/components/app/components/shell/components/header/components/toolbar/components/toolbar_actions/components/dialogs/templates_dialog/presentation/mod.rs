use super::components::templates_dialog_body::components::template_card::TemplateCardView;
use super::model::TemplatesDialogModel;
use crate::services::announcer::context::use_announcer;
use crate::services::customkeys::context::{use_custom_keys_service, use_upload_status};
use crate::services::customkeys::upload_status::UploadStatus;
use dioxus::prelude::{Callback, EventHandler, WritableExt, use_hook};
use domain_driven_design_core::command::SynchronousCommandHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;
use toast_application::announcement::Announcement;
use toast_application::announcement::lifetime::Lifetime;
use toast_application::announcement::status::Status;
use warcraft_keybinds::ResolvedTemplate;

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
    let custom_keys_service = use_custom_keys_service();
    let mut upload_status = use_upload_status();
    let open = props.open;
    let on_open_change = props.on_open_change;
    let announcer = use_announcer();
    let resolved_templates = use_hook(ResolvedTemplate::resolve_all);
    let cards: Vec<TemplateCardView> = resolved_templates
        .iter()
        .map(|template| {
            let name = template.name().to_string();
            let description = template.description().to_string();
            let template_content = template.content();
            let toast_name = name.clone();
            let resolved_template = template.clone();
            let on_close = props.on_open_change;
            let on_apply = EventHandler::new(move |()| {
                let outcome = custom_keys_service.import_overlay(template_content);
                let binding_count = outcome.binding_count();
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
