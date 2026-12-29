use crate::game::model::GameModel;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::{Query, SynchronousQueryHandler};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct GameGuide<Model> {
    model: Model,
}

impl<Model> Layer for GameGuide<Model> {
    type Layer = ApplicationLayer;
}

impl<Model> ApplicationService for GameGuide<Model> {}

impl<Model> From<Model> for GameGuide<Model> {
    fn from(model: Model) -> Self {
        Self { model }
    }
}

impl<Model, QueryType> SynchronousQueryHandler<QueryType> for GameGuide<Model>
where
    Model: GameModel<QueryType>,
    QueryType: Query,
{
    fn resolve_query(&self, query: QueryType) -> QueryType::Output {
        self.model.answer_query(&query)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::game::query::IdentityQuery;
    use crate::identity::ObjectIdentity;
    use domain_driven_design_application::adapter::Adapter;
    use domain_driven_design_application::layer::InfrastructureLayer;
    use domain_driven_design_application::port::{DrivenPort, Port};

    struct ModelFixture;

    impl Layer for ModelFixture {
        type Layer = InfrastructureLayer;
    }

    impl Adapter for ModelFixture {}

    impl Port for ModelFixture {}

    impl DrivenPort for ModelFixture {}

    impl GameModel<IdentityQuery> for ModelFixture {
        fn answer_query(&self, query: &IdentityQuery) -> Option<ObjectIdentity> {
            Some(ObjectIdentity::from("hfoo"))
                .filter(|object_identity| object_identity.text() == query.text)
        }
    }

    #[test]
    fn a_guide_answers_with_its_model() {
        let guide = GameGuide::from(ModelFixture);

        let answers = ["hfoo", "hpea"].map(|text| {
            let text = String::from(text);
            guide.resolve_query(IdentityQuery { text })
        });

        assert_eq!(answers, [Some(ObjectIdentity::from("hfoo")), None]);
    }
}
