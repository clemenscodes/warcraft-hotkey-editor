use crate::grid::layout::{LayoutRepository, LayoutSelection};
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct LayoutService<Repository> {
    repository: Repository,
}

impl<Repository> Layer for LayoutService<Repository> {
    type Layer = ApplicationLayer;
}

impl<Repository> ApplicationService for LayoutService<Repository> {}

impl<Repository> From<Repository> for LayoutService<Repository> {
    fn from(repository: Repository) -> Self {
        Self { repository }
    }
}

impl<Repository: LayoutRepository> SynchronousCommandHandler<LayoutSelection>
    for LayoutService<Repository>
{
    type Outcome = Result<(), Repository::RepositoryError>;

    fn dispatch_command(&self, command: LayoutSelection) -> Self::Outcome {
        self.repository.try_save_layout(command.grid_layout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::grid::layout::GridLayout;
    use domain_driven_design_application::adapter::Adapter;
    use domain_driven_design_application::layer::InfrastructureLayer;
    use domain_driven_design_application::port::{DrivenPort, Port};
    use std::cell::Cell;
    use std::convert::Infallible;

    #[derive(Default)]
    struct RepositoryFixture {
        grid_layout: Cell<GridLayout>,
    }

    impl Layer for RepositoryFixture {
        type Layer = InfrastructureLayer;
    }

    impl Adapter for RepositoryFixture {}

    impl Port for RepositoryFixture {}

    impl DrivenPort for RepositoryFixture {}

    impl LayoutRepository for RepositoryFixture {
        type RepositoryError = Infallible;

        fn try_save_layout(&self, grid_layout: GridLayout) -> Result<(), Infallible> {
            self.grid_layout.set(grid_layout);
            Ok(())
        }
    }

    #[test]
    fn a_selection_replaces_the_present_layout() {
        let service = LayoutService::from(RepositoryFixture::default());
        let grid_layout = "WQERASDFZXCV".parse().expect("the text is a layout");

        let outcome = service.dispatch_command(LayoutSelection { grid_layout });

        assert_eq!(outcome, Ok(()));
        assert_eq!(service.repository.grid_layout.get(), grid_layout);
    }
}
