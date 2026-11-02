//! cargo run -p bdu-lift --features regen --example regen
fn main() -> std::io::Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    prost_build::Config::new()
        .protoc_executable(protoc_bin_vendored::protoc_bin_path().unwrap())
        .out_dir(root.join("src"))
        .compile_protos(&[root.join("proto/common_quality_data.proto")], &[root.join("proto")])
}
