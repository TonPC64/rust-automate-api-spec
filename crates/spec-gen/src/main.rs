use std::fs;
use std::path::Path;

fn write_spec(name: &str, api: utoipa::openapi::OpenApi) -> Result<(), Box<dyn std::error::Error>> {
    let dir = Path::new("apispec").join(name);
    fs::create_dir_all(&dir)?;
    let yaml = api.to_yaml()?;
    let path = dir.join("openapi.yaml");
    fs::write(&path, yaml)?;
    println!("Generated {}", path.display());
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    write_spec("axum", axum_api::openapi())?;
    write_spec("actix", actix_api::openapi())?;
    write_spec("rocket", rocket_api::openapi())?;
    Ok(())
}
