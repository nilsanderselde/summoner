use std::path::Path;

pub fn generate_clap_plugin(
    project_toml_path: &Path,
    output_dir: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let plugin_dir =
        summoner_project::clap_export::generate_clap_plugin(project_toml_path, output_dir)?;
    println!(
        "Successfully generated CLAP plugin template at {}",
        plugin_dir.display()
    );
    Ok(())
}
