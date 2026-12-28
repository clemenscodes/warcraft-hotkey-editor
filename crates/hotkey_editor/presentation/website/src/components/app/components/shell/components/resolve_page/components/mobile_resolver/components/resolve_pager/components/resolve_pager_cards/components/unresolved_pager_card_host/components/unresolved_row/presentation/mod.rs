use crate::components::app::components::shell::components::resolve_page::presentation::{
    MiniGridPosition, UnresolvedView,
};

pub(super) fn compose_tooltip_positions(unresolved_view: &UnresolvedView) -> Vec<MiniGridPosition> {
    let ability = unresolved_view.ability();
    let icon_address = ability.icon_address().map(str::to_owned);
    let position = unresolved_view.position();
    let tooltip_position = MiniGridPosition::from((position, icon_address));
    vec![tooltip_position]
}
