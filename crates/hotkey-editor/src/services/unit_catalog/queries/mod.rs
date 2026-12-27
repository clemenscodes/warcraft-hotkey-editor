pub mod unit_filter_query;
pub mod unit_roster_query;

#[cfg(test)]
pub(crate) fn assert_query<TheQuery>()
where
    TheQuery: stack_domain_driven_design_core::query::Query,
{
}
