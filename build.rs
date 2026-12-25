#![allow(unused_imports)]
use eyre::{eyre as err, Result};
use std::{
    env,
    path::{Path, PathBuf},
};

#[cfg(feature = "regenerate-capnp")]
fn capnpc_compile_dataset(name: &'static str) -> Result<()> {
    let mut command = capnpc::CompilerCommand::new();
    #[cfg(windows)]
    command.capnp_executable("prebuilt/capnp.exe");
    command.file(format!("src/datasets/{0}/{0}.capnp", name));
    command.output_path(".");
    command.default_parent_module(vec!["datasets".into(), name.into()]);
    command.run()?;
    Ok(())
}

#[cfg(feature = "regenerate-flatbuffers")]
fn flatc_compile_dataset(name: &'static str) -> Result<()> {
    #[cfg(windows)]
    let flatc = flatc_rust::Flatc::from_path("./prebuilt/flatc.exe");
    #[cfg(not(windows))]
    let flatc = flatc_rust::Flatc::from_env_path();

    flatc.run(flatc_rust::Args {
        lang: "rust",
        inputs: &[Path::new(&format!("./src/datasets/{0}/{0}.fbs", name))],
        out_dir: Path::new(&format!("./src/datasets/{}", name)),
        extra: &["--gen-onefile"],
        ..Default::default()
    })?;
    Ok(())
}

#[cfg(any(
    feature = "regenerate-buffa",
    feature = "regenerate-prost",
    feature = "regenerate-protobuf",
    feature = "regenerate-protobuf4"
))]
fn ensure_protoc() {
    if cfg!(windows) && env::var("PROTOC").is_err() {
        let abs = env::current_dir().unwrap().join("prebuilt/protoc.exe");
        env::set_var("PROTOC", abs);
    }
}

#[cfg(feature = "regenerate-buffa")]
fn buffa_compile_dataset(name: &'static str) -> Result<()> {
    ensure_protoc();
    let out_dir = format!("./src/datasets/{name}/{name}_buffa");
    std::fs::create_dir_all(&out_dir)?;
    buffa_build::Config::new()
        .files(&[format!("./src/datasets/{name}/{name}.proto")])
        .includes(&[format!("./src/datasets/{name}/")])
        .out_dir(out_dir)
        .include_file("mod.rs")
        .compile()
        .map_err(|err| err!("{err}"))?;
    Ok(())
}

#[cfg(feature = "regenerate-prost")]
fn prost_compile_dataset(name: &'static str) -> Result<()> {
    ensure_protoc();
    let mut prost_config = prost_build::Config::new();
    prost_config.protoc_arg("--experimental_allow_proto3_optional");
    prost_config.out_dir(format!("./src/datasets/{name}"));
    prost_config.compile_protos(
        &[format!("./src/datasets/{name}/{name}.proto").as_str()],
        &["src"],
    )?;
    Ok(())
}

#[cfg(feature = "regenerate-protobuf")]
fn protobuf_compile_dataset(name: &'static str) -> Result<()> {
    ensure_protoc();
    let out_dir = format!("./src/datasets/{name}/{name}_protobuf");
    std::fs::create_dir_all(&out_dir)?;
    protobuf_codegen::Codegen::new()
        .protoc()
        .protoc_extra_arg("--experimental_allow_proto3_optional")
        .out_dir(out_dir)
        .inputs(&[format!("./src/datasets/{name}/{name}.proto")])
        .include(format!("./src/datasets/{name}/"))
        .run()
        .map_err(|err| err!(err.into_boxed_dyn_error()))?;
    Ok(())
}

#[cfg(feature = "regenerate-protobuf4")]
fn protobuf4_compile_dataset(name: &'static str) -> Result<()> {
    ensure_protoc();
    let out_dir = format!("./protobuf4-generated/src/{name}");
    std::fs::create_dir_all(&out_dir)?;
    protobuf4_codegen::CodeGen::new()
        .include(format!("./src/datasets/{name}"))
        .inputs([format!("{name}.proto")])
        .output_dir(out_dir)
        .generate_and_compile()
        .map_err(eyre::Report::msg)?;
    Ok(())
}

fn main() -> Result<()> {
    #[cfg(any(
        feature = "regenerate-buffa",
        feature = "regenerate-capnp",
        feature = "regenerate-flatbuffers",
        feature = "regenerate-prost",
        feature = "regenerate-protobuf",
        feature = "regenerate-protobuf4",
    ))]
    {
        const DATASETS: &[&str] = &["log", "mesh", "minecraft_savedata", "mk48", "telemetry"];
        for &name in DATASETS.iter() {
            #[cfg(feature = "regenerate-buffa")]
            buffa_compile_dataset(name)?;
            #[cfg(feature = "regenerate-capnp")]
            capnpc_compile_dataset(name)?;
            #[cfg(feature = "regenerate-flatbuffers")]
            flatc_compile_dataset(name)?;
            #[cfg(feature = "regenerate-prost")]
            prost_compile_dataset(name)?;
            #[cfg(feature = "regenerate-protobuf")]
            protobuf_compile_dataset(name)?;
            #[cfg(feature = "regenerate-protobuf4")]
            protobuf4_compile_dataset(name)?;
        }
    }
    Ok(())
}
