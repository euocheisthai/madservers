use std::{env, fs, io, path::Path};

pub fn bootstrap(bootstrap_scenario_name: String) -> Result<(), recursive_copy::CopyError> {
    let binding = env::var("MADSERVERS_SCENARIOS_PATH").unwrap_or("./scenarios".to_string());
    let s_base_dir: &Path = Path::new(&binding);
    let t_dir: &Path = Path::new("./src/template");
    let dst_dir = s_base_dir.join(&bootstrap_scenario_name);

    fs::create_dir_all(s_base_dir)?;
    match fs::create_dir(&dst_dir) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!(
                    "scenario '{}' already exists at {}",
                    bootstrap_scenario_name,
                    dst_dir.display()
                ),
            )
            .into());
        }
        Err(e) => return Err(e.into()),
    }

    let copy_opts = recursive_copy::CopyOptions {
        content_only: true,
        ..Default::default()
    };
    recursive_copy::copy_all(t_dir, dst_dir.as_path(), &copy_opts)?;
    Ok(())
}
