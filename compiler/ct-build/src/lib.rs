use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    pub name: String,
    pub entry: Option<String>,
}

impl Default for Package {
    fn default() -> Self {
        Self {
            name: "unnamed".into(),
            entry: Some("src/main.ct".into()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub package: Package,
}

impl Manifest {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        toml::from_str(&text).map_err(|error| error.to_string())
    }

    pub fn entry(&self, project: impl AsRef<Path>) -> PathBuf {
        project
            .as_ref()
            .join(self.package.entry.as_deref().unwrap_or("src/main.ct"))
    }
}

pub fn write_default(project: impl AsRef<Path>, name: &str) -> Result<(), String> {
    let project = project.as_ref();
    std::fs::create_dir_all(project.join("src")).map_err(|error| error.to_string())?;
    std::fs::create_dir_all(project.join("tests")).map_err(|error| error.to_string())?;
    std::fs::write(
        project.join("ct.toml"),
        format!("[package]\nname = \"{name}\"\nentry = \"src/main.ct\"\n"),
    )
    .map_err(|error| error.to_string())?;
    std::fs::write(
        project.join("src/main.ct"),
        "fn main() -> i32 {\n    println(\"hello\")\n    return 0\n}\n",
    )
    .map_err(|error| error.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_loads_manifest() {
        let directory = std::env::temp_dir().join(format!("ct-manifest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        write_default(&directory, "demo").unwrap();
        let manifest = Manifest::load(directory.join("ct.toml")).unwrap();
        assert_eq!(manifest.package.name, "demo");
        assert_eq!(manifest.entry(&directory), directory.join("src/main.ct"));
        let _ = std::fs::remove_dir_all(directory);
    }
}
