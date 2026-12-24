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
    pub license: Option<String>,
    pub keywords: Vec<String>,
}

impl Package {
    pub fn from_astra_file(content: &str) -> Result<Self, String> {
        let mut name = String::new();
        let mut version = String::from("0.1.0");
        let mut description = String::new();
        let mut author = String::new();
        let mut dependencies = HashMap::new();
        let mut repository = None;
        let mut license = None;
        let mut keywords = Vec::new();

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
            } else if line.starts_with("license ") {
                license = Some(
                    line.replace("license ", "")
                        .replace("\"", "")
                        .trim()
                        .to_string(),
                );
            } else if line.starts_with("keywords ") {
                let kw = line
                    .replace("keywords ", "")
                    .replace("\"", "")
                    .trim()
                    .to_string();
                keywords = kw.split(',').map(|s| s.trim().to_string()).collect();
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
            license,
            keywords,
        })
    }

    pub fn to_astra_file(&self) -> String {
        let mut content = String::new();
        content.push_str(&format!("package {} {{\n", self.name));
        content.push_str(&format!("  version = \"{}\"\n", self.version));

        if !self.description.is_empty() {
            content.push_str(&format!("  description = \"{}\"\n", self.description));
        }

        if !self.author.is_empty() {
            content.push_str(&format!("  author = \"{}\"\n", self.author));
        }

        for (dep, ver) in &self.dependencies {
            content.push_str(&format!("  dependency \"{}:{}\"\n", dep, ver));
        }

        if let Some(repo) = &self.repository {
            content.push_str(&format!("  repository = \"{}\"\n", repo));
        }

        if let Some(license) = &self.license {
            content.push_str(&format!("  license = \"{}\"\n", license));
        }

        if !self.keywords.is_empty() {
            content.push_str(&format!("  keywords = \"{}\"\n", self.keywords.join(", ")));
        }

        content.push_str("}\n");
        content
    }
}

pub struct PackageManager {
    pub registry_path: PathBuf,
    pub cache_path: PathBuf,
    pub workspace_path: PathBuf,
}

impl PackageManager {
    pub fn new() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let registry_path = home.join(".astra").join("registry");
        let cache_path = home.join(".astra").join("cache");
        let workspace_path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

        if !registry_path.exists() {
            let _ = fs::create_dir_all(&registry_path);
        }
        if !cache_path.exists() {
            let _ = fs::create_dir_all(&cache_path);
        }

        Self {
            registry_path,
            cache_path,
            workspace_path,
        }
    }

    pub fn get_package_file(&self) -> Option<PathBuf> {
        let package_file = self.workspace_path.join("astra.toml");
        if package_file.exists() {
            Some(package_file)
        } else {
            None
        }
    }

    pub fn load_package(&self) -> Result<Package, String> {
        if let Some(file) = self.get_package_file() {
            let content = fs::read_to_string(&file)
                .map_err(|e| format!("Failed to read package file: {}", e))?;
            Package::from_astra_file(&content)
        } else {
            Err("No astra.toml found".to_string())
        }
    }

    pub fn resolve_dependencies(&self, package: &Package) -> Result<Vec<Package>, String> {
        let mut resolved = Vec::new();
        let mut to_resolve: Vec<(String, String)> = package
            .dependencies
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();

        while !to_resolve.is_empty() {
            let (name, version) = to_resolve.remove(0);

            if resolved.iter().any(|p: &Package| p.name == name) {
                continue;
            }

            match self.resolve_package(&name, &version) {
                Ok(dep) => {
                    for (d_name, d_ver) in &dep.dependencies {
                        to_resolve.push((d_name.clone(), d_ver.clone()));
                    }
                    resolved.push(dep);
                }
                Err(e) => {
                    return Err(format!("Failed to resolve {}: {}", name, e));
                }
            }
        }

        Ok(resolved)
    }

    fn resolve_package(&self, name: &str, _version: &str) -> Result<Package, String> {
        let package_path = self.cache_path.join(name);

        if package_path.join("astra.toml").exists() {
            let content = fs::read_to_string(package_path.join("astra.toml"))
                .map_err(|e| format!("Failed to read: {}", e))?;
            Package::from_astra_file(&content)
        } else {
            Err(format!("Package {} not found in cache", name))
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

        // Create astra.toml
        let astra_toml = format!(
            r#"package {} {{
  version = "{}"
  description = "Auto-installed package"
}}"#,
            name, version
        );

        fs::write(package_path.join("astra.toml"), astra_toml)
            .map_err(|e| format!("Failed to write package file: {}", e))?;

        println!("Successfully installed {} v{}", name, version);
        Ok(())
    }

    pub fn publish(&self, package_file: &str) -> Result<(), String> {
        let content = fs::read_to_string(package_file)
            .map_err(|e| format!("Failed to read package file: {}", e))?;

        let package = Package::from_astra_file(&content)?;

        println!("Publishing package: {} v{}", package.name, package.version);

        let registry_file = self.registry_path.join(format!("{}.astra", package.name));

        if registry_file.exists() {
            return Err("Package already exists in registry".to_string());
        }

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

    pub fn list_installed(&self) -> Vec<Package> {
        let mut packages = Vec::new();

        if let Ok(entries) = fs::read_dir(&self.cache_path) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    let toml_path = entry.path().join("astra.toml");
                    if toml_path.exists() {
                        if let Ok(content) = fs::read_to_string(&toml_path) {
                            if let Ok(pkg) = Package::from_astra_file(&content) {
                                packages.push(pkg);
                            }
                        }
                    }
                }
            }
        }

        packages
    }

    pub fn uninstall(&self, name: &str) -> Result<(), String> {
        let package_path = self.cache_path.join(name);

        if !package_path.exists() {
            return Err(format!("Package {} not installed", name));
        }

        fs::remove_dir_all(&package_path)
            .map_err(|e| format!("Failed to remove package: {}", e))?;

        println!("Successfully uninstalled {}", name);
        Ok(())
    }

    pub fn update(&self, name: &str) -> Result<(), String> {
        println!("Updating {}...", name);
        self.uninstall(name)?;
        self.install(name, "latest")
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pm = PackageManager::new();

    if args.len() < 2 {
        println!("AstraLang Package Manager (apm)");
        println!();
        println!("Usage:");
        println!("  apm init <name>           Initialize a new package");
        println!("  apm install <package>      Install a package");
        println!("  apm uninstall <package>    Uninstall a package");
        println!("  apm update <package>       Update a package");
        println!("  apm publish <file>        Publish a package");
        println!("  apm search <query>        Search for packages");
        println!("  apm list                   List installed packages");
        println!("  apm deps                   Show dependencies");
        return;
    }

    match args[1].as_str() {
        "init" => {
            let name = args.get(2).map(|s| s.as_str()).unwrap_or("my-package");
            println!("Initializing package: {}", name);

            let astra_toml = format!(
                r#"package {} {{
  version = "0.1.0"
  description = "A new AstraLang package"
  author = "Your Name"
}}"#,
                name
            );

            fs::write("astra.toml", astra_toml).expect("Failed to write astra.toml");

            fs::create_dir_all("src").expect("Failed to create src directory");

            let main_content = r#"fn main() {
    println("Hello from {}!");
}"#
            .replace("{}", &name);

            fs::write("src/main.astra", main_content).expect("Failed to write main.astra");

            println!("Package initialized!");
            println!("  - astra.toml");
            println!("  - src/main.astra");
        }
        "install" => {
            if args.len() < 3 {
                println!("Usage: apm install <package>[@version]");
                return;
            }
            let package_spec = &args[2];
            let name = package_spec.split('@').next().unwrap_or(package_spec);
            let version = package_spec.split('@').nth(1).unwrap_or("latest");

            if let Err(e) = pm.install(name, version) {
                eprintln!("Error: {}", e);
            }
        }
        "uninstall" => {
            if args.len() < 3 {
                println!("Usage: apm uninstall <package>");
                return;
            }

            if let Err(e) = pm.uninstall(&args[2]) {
                eprintln!("Error: {}", e);
            }
        }
        "update" => {
            if args.len() < 3 {
                println!("Usage: apm update <package>");
                return;
            }

            if let Err(e) = pm.update(&args[2]) {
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
                    if !pkg.author.is_empty() {
                        println!("  Author: {}", pkg.author);
                    }
                    if !pkg.dependencies.is_empty() {
                        let dep_names: Vec<String> = pkg.dependencies.keys().cloned().collect();
                        println!("  Dependencies: {}", dep_names.join(", "));
                    }
                }
            }
        }
        "list" => {
            println!("Installed packages:");
            let packages = pm.list_installed();
            if packages.is_empty() {
                println!("  (none)");
            } else {
                for pkg in packages {
                    println!("  {} v{}", pkg.name, pkg.version);
                }
            }
        }
        "deps" => match pm.load_package() {
            Ok(pkg) => {
                println!("Package: {} v{}", pkg.name, pkg.version);
                println!("Dependencies:");
                if pkg.dependencies.is_empty() {
                    println!("  (none)");
                } else {
                    let resolved = pm.resolve_dependencies(&pkg).unwrap_or_default();
                    for dep in resolved {
                        println!("  {} v{}", dep.name, dep.version);
                    }
                }
            }
            Err(e) => {
                eprintln!("Error: {}", e);
            }
        },
        _ => {
            println!("Unknown command: {}", args[1]);
        }
    }
}
