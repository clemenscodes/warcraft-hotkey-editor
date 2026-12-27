use super::model::AttackMatchupModel;
use crate::components::app::components::shell::components::editor_page::components::shared::unit_detail_trigger::components::unit_detail_dialog::components::unit_detail_dialog_body::components::unit_stats_panel::components::shared::matchup::{MatchupStrength, MatchupSubject};
use warcraft_api::Matchup;
use warcraft_api::MatchupPairing;
use stack_domain_driven_design_core::presentation::Presentation;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

pub(super) struct AttackMatchupPresentation {
    pub(super) subject: MatchupSubject,
    pub(super) multiplier: f32,
    pub(super) title: String,
    pub(super) strength: MatchupStrength,
}

pub(super) fn use_attack_matchup(props: &AttackMatchupModel) -> AttackMatchupPresentation {
    let attack_type = props.attack_type;
    let defense_type = props.defense_type;
    let matchup = Matchup::from(MatchupPairing::new(attack_type, defense_type));
    let multiplier = matchup.multiplier();
    let subject = MatchupSubject::Defense(defense_type);
    let title = format!("vs {defense_type}");
    let attacker_strength = matchup.strength();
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
