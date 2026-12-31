//! Build the grammar bundle and describe exactly the inputs used to create it.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use syntect::parsing::{SyntaxDefinition, SyntaxSet};

pub const SOURCE_DOMAIN: &str = "satz-plugin-syntect-source-v1";

pub fn bind() {
    let manifest = PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR"),
    );
    let inputs = satz_wit::sources::read(&manifest).expect("declared guest build inputs");
    let inventory: Vec<_> = inputs
        .iter()
        .map(|(name, bytes)| {
            println!("cargo:rerun-if-changed={name}");
            json!({"path":name,"size":bytes.len(),"sha256":format!("{:x}",Sha256::digest(bytes))})
        })
        .collect();
    let source = serde_json::to_vec(&inventory).expect("serialize JSON");
    let binding = Sha256::new()
        .chain_update(SOURCE_DOMAIN)
        .chain_update([0])
        .chain_update(&source)
        .finalize();
    let binding = format!("{binding:x}");
    // Use the same declared bytes for the guest, source digest and catalogue.
    let mut builder = SyntaxSet::load_defaults_newlines().into_builder();
    for (name, bytes) in &inputs {
        if name.ends_with(".sublime-syntax") {
            let text = std::str::from_utf8(bytes).unwrap_or_else(|error| panic!("{name}: {error}"));
            let syntax = SyntaxDefinition::load_from_str(text, true, None)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
            builder.add(syntax);
        }
    }
    let set = builder.build();
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    syntect::dumps::dump_to_uncompressed_file(&set, out.join("syntaxes.packdump"))
        .expect("write linked syntax set");
    let styles: Value = serde_json::from_slice(&inputs["styles.json"]).expect("valid styles");
    let mut languages = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut claims = Vec::new();
    for syntax in set.syntaxes().iter().filter(|syntax| !syntax.hidden) {
        languages.push(json!({"name": syntax.name, "extensions": syntax.file_extensions}));
        for name in std::iter::once(&syntax.name).chain(&syntax.file_extensions) {
            if !name.is_empty() && seen.insert(name.to_ascii_lowercase()) {
                claims.push(name);
            }
        }
    }
    let meta = json!({
        "batch_styled_text": true,
        "text_styles": styles,
        "target": std::env::var("TARGET").expect("Cargo sets TARGET"),
        "source_binding": binding,
        "source_inventory": inventory,
        "source_domain": SOURCE_DOMAIN,
        "toolchain": "rustc 1.99.1",
        "languages": languages
    });
    satz_wit::build::Plugin::builder(env!("CARGO_PKG_NAME"))
        .code_block(claims)
        .named("highlight")
        .settings()
        .metadata(&meta)
        .build()
        .expect("valid plugin declaration");
}
