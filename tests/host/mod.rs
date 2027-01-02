//! Call the packaged plugin through its public WIT world.
use wasmtime::{
    Engine, Store,
    component::{Component, Linker},
};

pub mod bindings {
    include!(concat!(env!("OUT_DIR"), "/test_host.rs"));
}

pub fn load() -> (Store<()>, bindings::ComposeCodeBlock) {
    let path = std::env::var_os("SATZ_TEST_WASM")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            let status = std::process::Command::new(env!("CARGO"))
                .args([
                    "build",
                    "--locked",
                    "--release",
                    "--target",
                    "wasm32-unknown-unknown",
                ])
                .status()
                .expect("build plugin");
            assert!(status.success());
            std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
                .parent()
                .expect("target directory")
                .join("wasm32-unknown-unknown/release/satz_plugin_syntect.wasm")
        });
    let wasm = std::fs::read(path).expect("read plugin");
    let bytes = wit_component::ComponentEncoder::default()
        .module(&wasm)
        .expect("embedded WIT")
        .validate(true)
        .encode()
        .expect("encode component");
    let engine = Engine::default();
    let component = Component::new(&engine, bytes).expect("compile plugin");
    let mut store = Store::new(&engine, ());
    let guest =
        bindings::ComposeCodeBlock::instantiate(&mut store, &component, &Linker::new(&engine))
            .expect("instantiate without imports");
    (store, guest)
}
