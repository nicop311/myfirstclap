use anyhow::Result;
use vergen_git2::{
    BuildBuilder, CargoBuilder, Emitter, Git2Builder, RustcBuilder, SysinfoBuilder,
};

fn main() -> Result<()> {
    // vergen_git2 builder hardcodes the git describe options --tags and --dirty to false.
    // Calling .all() then .describe(true, true, None) overrides both to true.
    // See https://github.com/rustyhorde/vergen/issues/408#issuecomment-2790357035
    let mut git2_builder = Git2Builder::default();
    git2_builder.all().describe(true, true, None);
    let git2 = git2_builder.build()?;

    Emitter::default()
        .add_instructions(&BuildBuilder::all_build()?)?
        .add_instructions(&CargoBuilder::all_cargo()?)?
        .add_instructions(&RustcBuilder::all_rustc()?)?
        .add_instructions(&SysinfoBuilder::all_sysinfo()?)?
        .add_instructions(&git2)?
        .emit()?;

    Ok(())
}
