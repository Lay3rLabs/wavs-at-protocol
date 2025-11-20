use crate::wavs::{operator::input::TriggerData, types::events::TriggerDataCron};

wit_bindgen::generate!({
    path: "../../wit-definitions/operator/wit",
    world: "wavs-world",
    generate_all,
    with: {
        "wasi:io/poll@0.2.0": wasip2::io::poll
    },
    features: ["tls"]
});

struct Component;

impl Guest for Component {
    fn run(action: TriggerAction) -> std::result::Result<Vec<WasmResponse>, String> {
        let _username =
            host::config_var("username").ok_or("No AT Protocol username provided".to_string())?;

        match action.data {
            TriggerData::Cron(TriggerDataCron { trigger_time: _ }) => Ok(vec![]),
            _ => unimplemented!("Trigger data variant not implemented"),
        }
    }
}

export!(Component);
