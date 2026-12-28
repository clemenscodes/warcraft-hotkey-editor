pub mod components;
mod model;
mod view;

pub use view::CombatRowsView;
mod style;

use components::attack_speed_row::AttackSpeedRow;
use components::damage_rate_row::DamageRateRow;
use components::hit_damage_row::HitDamageRow;
use components::range_row::RangeRow;
use components::weapon_type_row::WeaponTypeRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CombatRowsModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CombatRows(props: CombatRowsView) -> Element {
    let model = CombatRowsModel::from(&props);
    let damage = model.damage;
    let range = model.range;
    let speed = model.speed;
    let damage_rate = model.damage_rate;
    let attack_type = model.attack_type;
    rsx! {
        div {
            class: CLASS,
            HitDamageRow {
                value: damage,
            }
            RangeRow {
                value: range,
            }
            AttackSpeedRow {
                value: speed,
            }
            DamageRateRow {
                value: damage_rate,
            }
            WeaponTypeRow {
                value: attack_type,
            }
        }
    }
}

assert_component!(CombatRows);
