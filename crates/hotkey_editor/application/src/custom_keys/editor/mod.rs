use crate::custom_keys::command::KeysCommand;
use crate::custom_keys::model::{KeyChangeModel, KeyQueryModel};
use crate::custom_keys::query::TextQuery;
use crate::custom_keys::repository::KeysRepository;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::{Query, SynchronousQueryHandler};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct KeysEditor<Repository, Model> {
    repository: Repository,
    model: Model,
}

impl<Repository, Model> Layer for KeysEditor<Repository, Model> {
    type Layer = ApplicationLayer;
}

impl<Repository, Model> ApplicationService for KeysEditor<Repository, Model> {}

impl<Repository, Model> From<(Repository, Model)> for KeysEditor<Repository, Model> {
    fn from((repository, model): (Repository, Model)) -> Self {
        Self { repository, model }
    }
}

impl<Repository, Model, CommandType> SynchronousCommandHandler<CommandType>
    for KeysEditor<Repository, Model>
where
    Repository: KeysRepository,
    Model: KeyChangeModel<CommandType>,
    CommandType: KeysCommand,
{
    type Outcome = Result<CommandType::Outcome, Repository::RepositoryError>;

    fn dispatch_command(&self, command: CommandType) -> Self::Outcome {
        let Self { repository, model } = self;
        let keys_text = repository.try_read_text()?;
        let (keys_text, outcome) = model.change_text(&keys_text, command).into();
        repository.try_save_text(keys_text)?;
        Ok(outcome)
    }
}

impl<Repository, Model, QueryType> SynchronousQueryHandler<TextQuery<QueryType>>
    for KeysEditor<Repository, Model>
where
    Model: KeyQueryModel<QueryType>,
    QueryType: Query,
{
    fn resolve_query(&self, text_query: TextQuery<QueryType>) -> QueryType::Output {
        let TextQuery { keys_text, query } = text_query;
        self.model.answer_query(&keys_text, &query)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::collision::cross_unit::CrossUnitReport;
    use crate::custom_keys::KeysText;
    use crate::custom_keys::command::KeysImport;
    use crate::custom_keys::command::keys_import::BindingCount;
    use crate::custom_keys::query::CrossUnitCollisionQuery;
    use domain_driven_design_application::adapter::Adapter;
    use domain_driven_design_application::change::Change;
    use domain_driven_design_application::layer::InfrastructureLayer;
    use domain_driven_design_application::port::{DrivenPort, Port};
    use std::cell::RefCell;

    #[derive(Debug, PartialEq, Eq)]
    enum ErrorFixture {
        Absence,
        Lock,
    }

    #[derive(Default)]
    struct RepositoryFixture {
        keys_text: RefCell<Option<KeysText>>,
        lock: bool,
    }

    impl Layer for RepositoryFixture {
        type Layer = InfrastructureLayer;
    }

    impl Adapter for RepositoryFixture {}

    impl Port for RepositoryFixture {}

    impl DrivenPort for RepositoryFixture {}

    impl KeysRepository for RepositoryFixture {
        type RepositoryError = ErrorFixture;

        fn try_read_text(&self) -> Result<KeysText, ErrorFixture> {
            self.keys_text.borrow().clone().ok_or(ErrorFixture::Absence)
        }

        fn try_save_text(&self, keys_text: KeysText) -> Result<(), ErrorFixture> {
            if self.lock {
                return Err(ErrorFixture::Lock);
            }
            self.keys_text.replace(Some(keys_text));
            Ok(())
        }
    }

    struct TextModel;

    impl Layer for TextModel {
        type Layer = InfrastructureLayer;
    }

    impl Adapter for TextModel {}

    impl Port for TextModel {}

    impl DrivenPort for TextModel {}

    impl KeyChangeModel<KeysImport> for TextModel {
        fn change_text(
            &self,
            keys_text: &KeysText,
            command: KeysImport,
        ) -> Change<KeysText, BindingCount> {
            let next_text = format!("{keys_text}{}", command.text);
            let binding_count = BindingCount {
                ability_count: command.text.len(),
                command_count: 0,
            };
            Change::from((KeysText::from(next_text), binding_count))
        }
    }

    impl KeyQueryModel<CrossUnitCollisionQuery> for TextModel {
        fn answer_query(&self, _: &KeysText, _: &CrossUnitCollisionQuery) -> CrossUnitReport {
            CrossUnitReport::default()
        }
    }

    fn editor_factory(text: Option<&str>, lock: bool) -> KeysEditor<RepositoryFixture, TextModel> {
        let repository = RepositoryFixture {
            keys_text: RefCell::new(text.map(KeysText::from)),
            lock,
        };
        KeysEditor::from((repository, TextModel))
    }

    fn import_factory() -> KeysImport {
        KeysImport {
            text: String::from("[AHbz]"),
        }
    }

    #[test]
    fn a_command_changes_the_text_of_the_repository() {
        let editor = editor_factory(Some("[CmdMove]"), false);

        let outcome = editor.dispatch_command(import_factory());

        let ability_count = outcome.map(|binding_count| binding_count.ability_count);
        assert_eq!(ability_count, Ok(6));
        let text_expectation = editor.repository.try_read_text();
        assert_eq!(text_expectation, Ok(KeysText::from("[CmdMove][AHbz]")));
    }

    #[test]
    fn a_repository_that_fails_ends_the_command() {
        let editors = [editor_factory(None, false), editor_factory(Some(""), true)];

        let outcomes = editors.map(|editor| editor.dispatch_command(import_factory()));

        let errors = [Err(ErrorFixture::Absence), Err(ErrorFixture::Lock)];
        assert_eq!(outcomes, errors);
    }

    #[test]
    fn a_query_is_answered_from_its_own_text() {
        let editor = editor_factory(None, false);
        let text_query = TextQuery {
            keys_text: KeysText::default(),
            query: CrossUnitCollisionQuery,
        };

        let report = editor.resolve_query(text_query);

        assert_eq!(report, CrossUnitReport::default());
    }
}
