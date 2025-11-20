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
    fn run(_action: TriggerAction) -> std::result::Result<Vec<WasmResponse>, String> {
        todo!()
    }
}

export!(Component);
