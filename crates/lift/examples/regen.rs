//! cargo run -p webjit-lift --features regen --example regen
fn main() -> std::io::Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut config = prost_build::Config::new();
    config
        .protoc_executable(protoc_bin_vendored::protoc_bin_path().unwrap())
        .out_dir(root.join("src"));
    let mut descriptors = config.load_fds(
        &[root.join("proto/common_quality_data.proto")],
        &[root.join("proto")],
    )?;
    // prost-build 0.14 does not yet accept Editions. Edition 2023's explicit
    // presence has the same Rust representation as proto2 optional fields.
    for file in &mut descriptors.file {
        file.syntax = Some("proto2".into());
    }
    config.compile_fds(descriptors)
}
