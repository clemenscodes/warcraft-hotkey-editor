use std::fmt::Debug;

pub(crate) fn report_rejection<Value, Rejection: Debug>(outcome: Result<Value, Rejection>) {
    if let Err(rejection) = outcome {
        dioxus::logger::tracing::error!("the browser rejects a request: {rejection:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn a_rejection_ends_in_the_log() {
        let outcome: Result<(), &str> = Err("the browser is busy");

        report_rejection(outcome);

        assert!(outcome.is_err());
    }
}
