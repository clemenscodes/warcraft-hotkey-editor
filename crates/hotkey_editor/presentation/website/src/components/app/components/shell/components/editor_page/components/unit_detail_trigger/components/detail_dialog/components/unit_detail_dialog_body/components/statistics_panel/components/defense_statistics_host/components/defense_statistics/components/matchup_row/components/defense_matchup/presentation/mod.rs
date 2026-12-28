use dioxus::prelude::ReadableExt;
use crate::services::game_reference::use_game_reference;
use super::model::DefenseMatchupModel;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::matchup::{MatchupStrength, MatchupSubject};
use warcraft_core_statistics::Matchup;
use domain_driven_design_core::presentation::Presentation;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

pub(super) struct DefenseMatchupPresentation {
    pub(super) subject: MatchupSubject,
    pub(super) multiplier: f32,
    pub(super) title: String,
    pub(super) strength: MatchupStrength,
}

pub(super) fn use_defense_matchup(props: &DefenseMatchupModel) -> DefenseMatchupPresentation {
    let attack_type = props.attack_type;
    let defense_type = props.defense_type;
    let game_reference = use_game_reference();
    let reference_guard = game_reference.read();
    let damage_matrix = reference_guard
        .catalog()
        .gameplay_constants()
        .damage_matrix();
    let matchup = Matchup::from((attack_type, defense_type, damage_matrix));
    let multiplier = matchup.damage_factor();
    let subject = MatchupSubject::Attack(attack_type);
    let title = format!("{attack_type} attacks");
    let attacker_strength = matchup.strength();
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
