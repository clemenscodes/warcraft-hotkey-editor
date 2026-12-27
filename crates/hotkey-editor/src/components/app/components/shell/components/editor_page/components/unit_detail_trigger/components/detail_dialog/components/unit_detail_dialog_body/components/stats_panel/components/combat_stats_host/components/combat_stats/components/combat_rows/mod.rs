pub mod components;
mod model;
mod view;

pub use view::CombatRowsView;
mod style;

use components::attack_speed_row::AttackSpeedRow;
use components::damage_per_second_row::DamagePerSecondRow;
use components::hit_damage_row::HitDamageRow;
use components::range_row::RangeRow;
use components::weapon_type_row::WeaponTypeRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CombatRowsModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CombatRows(props: CombatRowsModel) -> Element {
    let damage = props.damage;
    let range = props.range;
    let speed = props.speed;
    let damage_per_second = props.damage_per_second;
    let attack_type = props.attack_type;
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
            DamagePerSecondRow {
                value: damage_per_second,
            }
            WeaponTypeRow {
                value: attack_type,
            }
        }
    }
}

assert_component!(CombatRows);
