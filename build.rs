#[path = "build-support.rs"]
mod source_binding;

fn main() {
    source_binding::bind();
}
