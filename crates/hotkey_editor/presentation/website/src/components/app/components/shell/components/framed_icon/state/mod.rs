use super::icon_radius::IconRadius;
use super::model::FramedIconModel;

#[derive(Clone, Copy, PartialEq)]
pub enum FramedIconStyle {
    PlainTile,
    TileGlow,
    ControlPlain,
    CardGlow,
    Placeholder,
}

impl From<&FramedIconModel> for FramedIconStyle {
    fn from(props: &FramedIconModel) -> Self {
        let hover_glow = props.hover_glow;
        match props.radius {
            IconRadius::Tile if hover_glow => Self::TileGlow,
            IconRadius::Tile => Self::PlainTile,
            IconRadius::Control => Self::ControlPlain,
            IconRadius::Card => Self::CardGlow,
            IconRadius::Hairline => Self::Placeholder,
        }
    }
}
