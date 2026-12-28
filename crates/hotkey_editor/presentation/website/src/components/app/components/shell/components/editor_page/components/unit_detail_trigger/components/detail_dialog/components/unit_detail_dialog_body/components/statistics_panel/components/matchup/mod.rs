pub mod components;
mod model;
mod view;

pub use view::MatchupView;
mod state;
mod subject;

use components::neutral_matchup_host::NeutralMatchupHost;
use components::strong_matchup_host::StrongMatchupHost;
use components::weak_matchup_host::WeakMatchupHost;
use dioxus::prelude::{Element, component, rsx};
use model::MatchupModel;
pub use state::MatchupStrength;
pub use subject::MatchupSubject;
use tw_macro::assert_component;

#[component]
pub fn Matchup(props: MatchupView) -> Element {
    let model = MatchupModel::from(&props);
    let subject = model.subject;
    let multiplier = model.multiplier;
    let title = model.title;
    match model.strength {
        MatchupStrength::Strength => rsx! {
            StrongMatchupHost {
                subject,
                multiplier,
                title,
            }
        },
        MatchupStrength::Weakness => rsx! {
            WeakMatchupHost {
                subject,
                multiplier,
                title,
            }
        },
        MatchupStrength::Neutrality => rsx! {
            NeutralMatchupHost {
                subject,
                multiplier,
                title,
            }
        },
    }
}

assert_component!(Matchup);
