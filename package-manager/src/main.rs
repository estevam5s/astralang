use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub dependencies: HashMap<String, String>,
    pub repository: Option<String>,
}

impl Package {
    pub fn from_astra_file(content: &str) -> Result<Self, String> {
        let mut name = String::new();
        let mut version = String::from("0.1.0");
        let mut description = String::new();
        let mut author = String::new();
        let mut dependencies = HashMap::new();
        let mut repository = None;

        for line in content.lines() {
            let line = line.trim();
            if line.starts_with("package ") {
                name = line
                    .replace("package ", "")
                    .replace("{", "")
                    .trim()
                    .to_string();
            } else if line.starts_with("version ") {
                version = line
                    .replace("version ", "")
                    .replace("\"", "")
                    .trim()
                    .to_string();
            } else if line.starts_with("description ") {
                description = line
                    .replace("description ", "")
                    .replace("\"", "")
                    .trim()
                    .to_string();
            } else if line.starts_with("author ") {
                author = line
                    .replace("author ", "")
                    .replace("\"", "")
                    .trim()
                    .to_string();
            } else if line.starts_with("dependency ") {
                let dep = line
                    .replace("dependency ", "")
                    .replace("\"", "")
                    .trim()
                    .to_string();
                if let Some((name, version)) = dep.split_once(":") {
                    dependencies.insert(name.trim().to_string(), version.trim().to_string());
                }
            } else if line.starts_with("repository ") {
                repository = Some(
                    line.replace("repository ", "")
                        .replace("\"", "")
                        .trim()
                        .to_string(),
                );
            }
        }

        if name.is_empty() {
            return Err("Package name is required".to_string());
        }

        Ok(Package {
            name,
            version,
            description,
            author,
            dependencies,
            repository,
        })
    }
}

pub struct PackageManager {
    pub registry_path: PathBuf,
    pub cache_path: PathBuf,
}

impl PackageManager {
    pub fn new() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let registry_path = home.join(".astra").join("registry");
        let cache_path = home.join(".astra").join("cache");

        if !registry_path.exists() {
            let _ = fs::create_dir_all(&registry_path);
        }
        if !cache_path.exists() {
            let _ = fs::create_dir_all(&cache_path);
        }

        Self {
            registry_path,
            cache_path,
        }
    }

    pub fn install(&self, name: &str, version: &str) -> Result<(), String> {
        println!("Installing {} v{}", name, version);

        let package_path = self.cache_path.join(name);

        if package_path.exists() {
            println!("Package already installed");
            return Ok(());
        }

        fs::create_dir_all(&package_path)
            .map_err(|e| format!("Failed to create package directory: {}", e))?;

        println!("Successfully installed {} v{}", name, version);
        Ok(())
    }

    pub fn publish(&self, package_file: &str) -> Result<(), String> {
        let content = fs::read_to_string(package_file)
            .map_err(|e| format!("Failed to read package file: {}", e))?;

        let package = Package::from_astra_file(&content)?;

        println!("Publishing package: {} v{}", package.name, package.version);

        let registry_file = self.registry_path.join(format!("{}.astra", package.name));
        fs::write(&registry_file, &content)
            .map_err(|e| format!("Failed to publish package: {}", e))?;

        println!("Successfully published {}", package.name);
        Ok(())
    }

    pub fn search(&self, query: &str) -> Vec<Package> {
        let mut results = Vec::new();

        if let Ok(entries) = fs::read_dir(&self.registry_path) {
            for entry in entries.flatten() {
                if let Ok(content) = fs::read_to_string(entry.path()) {
                    if let Ok(pkg) = Package::from_astra_file(&content) {
                        if pkg.name.contains(query) || pkg.description.contains(query) {
                            results.push(pkg);
                        }
                    }
                }
            }
        }

        results
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pm = PackageManager::new();

    if args.len() < 2 {
        println!("AstraLang Package Manager (apm)");
        println!();
        println!("Usage:");
        println!("  apm install <package>    Install a package");
        println!("  apm publish <file>       Publish a package");
        println!("  apm search <query>       Search for packages");
        println!("  apm list                 List installed packages");
        return;
    }

    match args[1].as_str() {
        "install" => {
            if args.len() < 3 {
                println!("Usage: apm install <package>[@version]");
                return;
            }
            let package_spec = &args[2];
            let (name, version) = if let Some((n, v)) = package_spec.split_once('@') {
                (n, v)
            } else {
                (package_spec, "latest")
            };

            if let Err(e) = pm.install(name, version) {
                eprintln!("Error: {}", e);
            }
        }
        "publish" => {
            if args.len() < 3 {
                println!("Usage: apm publish <file>");
                return;
            }

            if let Err(e) = pm.publish(&args[2]) {
                eprintln!("Error: {}", e);
            }
        }
        "search" => {
            if args.len() < 3 {
                println!("Usage: apm search <query>");
                return;
            }

            let results = pm.search(&args[2]);

            if results.is_empty() {
                println!("No packages found");
            } else {
                for pkg in results {
                    println!("{} v{} - {}", pkg.name, pkg.version, pkg.description);
                }
            }
        }
        "list" => {
            println!("Installed packages:");
            if let Ok(entries) = fs::read_dir(&pm.cache_path) {
                for entry in entries.flatten() {
                    println!("  - {}", entry.file_name().to_string_lossy());
                }
            }
        }
        _ => {
            println!("Unknown command: {}", args[1]);
        }
    }
}
