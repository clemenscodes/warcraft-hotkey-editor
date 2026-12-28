#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum BurgerItemState {
    #[default]
    Idleness,
    Priority,
}
