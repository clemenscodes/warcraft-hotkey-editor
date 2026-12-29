use crate::grid::layout::GridLayout;
use domain_driven_design_application::port::DrivenPort;

pub trait LayoutRepository: DrivenPort {
    type RepositoryError;

    fn try_save_layout(&self, grid_layout: GridLayout) -> Result<(), Self::RepositoryError>;
}
