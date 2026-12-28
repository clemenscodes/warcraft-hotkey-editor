use domain_driven_design_core::aggregate_root::AggregateRoot;
use domain_driven_design_core::application_service::ApplicationService;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::repository::SynchronousRepository;
use domain_driven_design_core::service::SynchronousService;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AggregateService<Repository> {
    repository: Repository,
}

impl<Repository> From<Repository> for AggregateService<Repository> {
    fn from(repository: Repository) -> Self {
        Self { repository }
    }
}

impl<Repository> Layer for AggregateService<Repository> {
    type Layer = ApplicationLayer;
}

impl<Repository> ApplicationService for AggregateService<Repository> {}

impl<Aggregate, Repository> SynchronousService<Aggregate> for AggregateService<Repository>
where
    Aggregate: AggregateRoot,
    Repository: SynchronousRepository<Aggregate>,
{
    type Repository = Repository;

    fn repository(&self) -> &Self::Repository {
        &self.repository
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid_layout::selection::GridLayoutSelection;
    use domain_driven_design_core::dispatch::Dispatch;
    use keybind_core_layout::{GridLayout, GridLayoutIdentity};

    mod fixture {
        use super::*;
        use domain_driven_design_core::command::Command;
        use domain_driven_design_core::repository::{
            Addition, Aggregates, Identities, RepositoryError,
        };
        use std::convert::Infallible;
        use std::sync::Mutex;

        type LayoutError = RepositoryError<GridLayoutIdentity, Infallible>;

        #[derive(Default)]
        pub(super) struct GridLayoutRepository {
            grid_layout: Mutex<GridLayout>,
        }

        impl SynchronousRepository<GridLayout> for GridLayoutRepository {
            type RepositoryError = Infallible;

            fn try_read_aggregate(
                &self,
                _identity: &GridLayoutIdentity,
            ) -> Result<GridLayout, LayoutError> {
                Ok(*self.grid_layout.lock().expect("no test poisons the lock"))
            }

            fn try_read_aggregates(
                &self,
                _identities: &Identities<GridLayoutIdentity>,
            ) -> Result<Aggregates<GridLayout>, Infallible> {
                let grid_layout = *self.grid_layout.lock().expect("no test poisons the lock");
                Ok(Aggregates::from_iter([grid_layout]))
            }

            fn try_add_aggregate(&self, _aggregate: &GridLayout) -> Result<Addition, Infallible> {
                Ok(Addition::Collision)
            }

            fn try_save_aggregate(&self, aggregate: &GridLayout) -> Result<(), Infallible> {
                *self.grid_layout.lock().expect("no test poisons the lock") = *aggregate;
                Ok(())
            }

            fn try_change_aggregate<CommandType>(
                &self,
                dispatch: Dispatch<GridLayoutIdentity, CommandType>,
            ) -> Result<CommandType::Outcome, LayoutError>
            where
                CommandType: Command<GridLayout> + Send + 'static,
                CommandType::Outcome: Send + 'static,
            {
                let mut grid_layout = self.grid_layout.lock().expect("no test poisons the lock");
                let change = dispatch.command().change_aggregate(*grid_layout);
                *grid_layout = *change.aggregate();
                Ok(change.outcome())
            }

            fn try_delete_aggregate(
                &self,
                _identity: &GridLayoutIdentity,
            ) -> Result<GridLayout, LayoutError> {
                Ok(*self.grid_layout.lock().expect("no test poisons the lock"))
            }
        }
    }

    #[test]
    fn a_command_reaches_the_repository_of_the_service() {
        let mut coordinates = GridLayout::coordinates();
        let source = coordinates.next().expect("the grid has a slot");
        let target = coordinates.next().expect("the grid has a second slot");
        let grid_layout = GridLayout::default().swap_letters(source, target);
        let service = AggregateService::from(fixture::GridLayoutRepository::default());
        let selection = GridLayoutSelection::from(grid_layout);

        let outcome = service.try_dispatch_command(Dispatch::from((GridLayoutIdentity, selection)));

        let repository = service.repository();
        assert!(outcome.is_ok());
        assert_eq!(
            repository.try_read_aggregate(&GridLayoutIdentity),
            Ok(grid_layout)
        );
    }
}
