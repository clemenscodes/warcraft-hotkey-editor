use dioxus::prelude::ReadableExt;
use crate::services::editor::model::use_editor_model;
use super::model::DefenseMatchupModel;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::matchup::{MatchupStrength, MatchupSubject};
use domain_driven_design_application::query::SynchronousQueryHandler;
use hotkey_editor_application::game::query::MatchupQuery;
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

pub(super) struct DefenseMatchupPresentation {
    pub(super) subject: MatchupSubject,
    pub(super) multiplier: f32,
    pub(super) title: String,
    pub(super) strength: MatchupStrength,
}

pub(super) fn use_defense_matchup(props: &DefenseMatchupModel) -> DefenseMatchupPresentation {
    let attack_type = props.attack_type;
    let defense_type = props.defense_type;
    let editor_model = use_editor_model();
    let game_guide = editor_model.read().game_guide();
    let matchup = game_guide.resolve_query(MatchupQuery {
        attack_type,
        defense_type,
    });
    let multiplier = matchup.damage_factor;
    let subject = MatchupSubject::Attack(attack_type);
    let title = format!("{attack_type} attacks");
    let attacker_strength = matchup.strength;
    let defender_strength = attacker_strength.inversion();
    let strength = MatchupStrength::from(defender_strength);
    DefenseMatchupPresentation {
        subject,
        multiplier,
        title,
        strength,
    }
}

impl Layer for DefenseMatchupPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for DefenseMatchupPresentation {
    type Model = DefenseMatchupModel;
}
