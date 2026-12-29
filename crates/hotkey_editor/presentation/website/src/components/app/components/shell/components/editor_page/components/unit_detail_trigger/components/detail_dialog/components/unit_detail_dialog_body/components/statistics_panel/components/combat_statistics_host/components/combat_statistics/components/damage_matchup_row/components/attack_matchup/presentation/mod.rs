use dioxus::prelude::ReadableExt;
use crate::services::editor::model::use_editor_model;
use super::model::AttackMatchupModel;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::matchup::{MatchupStrength, MatchupSubject};
use domain_driven_design_application::query::SynchronousQueryHandler;
use hotkey_editor_application::game::query::MatchupQuery;
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

pub(super) struct AttackMatchupPresentation {
    pub(super) subject: MatchupSubject,
    pub(super) multiplier: f32,
    pub(super) title: String,
    pub(super) strength: MatchupStrength,
}

pub(super) fn use_attack_matchup(props: &AttackMatchupModel) -> AttackMatchupPresentation {
    let attack_type = props.attack_type;
    let defense_type = props.defense_type;
    let editor_model = use_editor_model();
    let game_guide = editor_model.read().game_guide();
    let matchup = game_guide.resolve_query(MatchupQuery {
        attack_type,
        defense_type,
    });
    let multiplier = matchup.damage_factor;
    let subject = MatchupSubject::Defense(defense_type);
    let title = format!("vs {defense_type}");
    let attacker_strength = matchup.strength;
    let strength = MatchupStrength::from(attacker_strength);
    AttackMatchupPresentation {
        subject,
        multiplier,
        title,
        strength,
    }
}

impl Layer for AttackMatchupPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for AttackMatchupPresentation {
    type Model = AttackMatchupModel;
}
