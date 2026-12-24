use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::Subcommand;

/// `cargo run -- make <kind> <name>` scaffolds files from `framework/stubs`.
#[derive(Subcommand)]
pub enum MakeKind {
    Controller { name: String },
    Service { name: String },
    Repository { name: String },
    Model { name: String },
    Request { name: String },
    Response { name: String },
    Middleware { name: String },
    Enum { name: String },
    Module { name: String },
}

pub async fn run(kind: MakeKind) -> Result<(), Box<dyn std::error::Error>> {
    generate_kind(Path::new("."), kind)?;
    Ok(())
}

fn generate_kind(root: &Path, kind: MakeKind) -> io::Result<()> {
    let (name, components, page) = match kind {
        MakeKind::Controller { name } => {
            (name, vec![("controllers", "controller", "controller")], true)
        }
        MakeKind::Service { name } => (name, vec![("services", "service", "service")], false),
        MakeKind::Repository { name } => {
            (name, vec![("repositories", "repository", "repository")], false)
        }
        MakeKind::Model { name } => (name, vec![("models", "model", "model")], false),
        MakeKind::Request { name } => (name, vec![("requests", "request", "request")], false),
        MakeKind::Response { name } => {
            (name, vec![("responses", "response", "response")], false)
        }
        MakeKind::Middleware { name } => {
            (name, vec![("middlewares", "middleware", "middleware")], false)
        }
        MakeKind::Enum { name } => (name, vec![("enums", "enum", "enum")], false),
        MakeKind::Module { name } => (
            name,
            vec![
                ("controllers", "controller", "module_controller"),
                ("services", "service", "module_service"),
                ("repositories", "repository", "module_repository"),
                ("models", "model", "model"),
                ("requests", "request", "request"),
                ("responses", "response", "response"),
            ],
            true,
        ),
    };
    generate(root, &name, &components, page)
}

fn generate(
    root: &Path,
    raw_name: &str,
    components: &[(&str, &str, &str)],
    page: bool,
) -> io::Result<()> {
    let name = normalize_name(raw_name)?;
    let mut targets: Vec<(PathBuf, &str)> = components
        .iter()
        .map(|(folder, kind, stub)| {
            (
                PathBuf::from("src")
                    .join(folder)
                    .join(format!("{name}_{kind}.rs")),
                *stub,
            )
        })
        .collect();
    if page {
        targets.push((PathBuf::from("templates").join(format!("{name}.html")), "page"));
    }

    for (path, _) in &targets {
        match fs::symlink_metadata(root.join(path)) {
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    format!("{} already exists; no files were generated", path.display()),
                ));
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
    }

    let mut files = Vec::new();
    for (path, stub) in targets {
        let stub_path = root.join("framework").join("stubs").join(format!("{stub}.stub"));
        let source = fs::read_to_string(&stub_path).map_err(|err| {
            io::Error::new(err.kind(), format!("cannot read {}: {err}", stub_path.display()))
        })?;
        files.push((path, render(&source, &name)));
    }

    for (path, _) in &files {
        fs::create_dir_all(root.join(path).parent().expect("generated path has a parent"))?;
    }
    for (path, content) in files {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(root.join(&path))?;
        file.write_all(content.as_bytes())?;
        println!("created {}", path.display());
    }
    Ok(())
}

fn normalize_name(value: &str) -> io::Result<String> {
    let starts_with_letter = value
        .as_bytes()
        .first()
        .is_some_and(|byte| byte.is_ascii_lowercase());
    let valid_parts = value.split(['_', '-']).all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    });
    if !starts_with_letter || !valid_parts || value == "self" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "name must start with a lowercase letter, contain only lowercase letters, digits, and single underscores or hyphens, and cannot be 'self'",
        ));
    }
    Ok(value.replace('-', "_"))
}

fn render(stub: &str, name: &str) -> String {
    stub.replace("{{name}}", name)
        .replace("{{NamePascal}}", &pascal_case(name))
}

fn pascal_case(value: &str) -> String {
    value
        .split('_')
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{generate_kind, normalize_name, MakeKind};

    struct TestProject(PathBuf);

    impl TestProject {
        fn new() -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let root = std::env::temp_dir().join(format!(
                "lds-make-test-{}-{time}-{id}",
                std::process::id()
            ));
            fs::create_dir(&root).unwrap();
            let stubs = root.join("framework").join("stubs");
            fs::create_dir_all(&stubs).unwrap();
            let source = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("framework")
                .join("stubs");
            for name in [
                "module_controller",
                "module_service",
                "module_repository",
                "model",
                "request",
                "response",
                "page",
            ] {
                fs::copy(source.join(format!("{name}.stub")), stubs.join(format!("{name}.stub")))
                    .unwrap();
            }
            Self(root)
        }
    }

    impl Drop for TestProject {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn normalizes_names_and_rejects_invalid_identifiers() {
        assert_eq!(normalize_name("billing-item2").unwrap(), "billing_item2");
        for name in ["", "../outside", "a/b", "a\\b", "1abc", "Foo", "a__b", "a-", "self"] {
            assert!(normalize_name(name).is_err(), "{name:?}");
        }
    }

    #[test]
    fn module_creates_every_connected_component() {
        let project = TestProject::new();
        generate_kind(
            &project.0,
            MakeKind::Module {
                name: "billing-item".to_owned(),
            },
        )
        .unwrap();

        for path in [
            "src/controllers/billing_item_controller.rs",
            "src/services/billing_item_service.rs",
            "src/repositories/billing_item_repository.rs",
            "src/models/billing_item_model.rs",
            "src/requests/billing_item_request.rs",
            "src/responses/billing_item_response.rs",
            "templates/billing_item.html",
        ] {
            assert!(project.0.join(path).is_file(), "{path}");
        }
        let controller =
            fs::read_to_string(project.0.join("src/controllers/billing_item_controller.rs")).unwrap();
        assert!(controller.contains("billing_item_service::find_by_id"));
        assert!(controller.contains("BillingItemResponse"));
    }

    #[test]
    fn module_refuses_conflicts_before_creating_any_files() {
        let project = TestProject::new();
        let existing = project.0.join("src/services/billing_service.rs");
        fs::create_dir_all(existing.parent().unwrap()).unwrap();
        fs::write(&existing, "keep this").unwrap();

        let error = generate_kind(
            &project.0,
            MakeKind::Module {
                name: "billing".to_owned(),
            },
        )
        .unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(existing).unwrap(), "keep this");
        assert!(!project.0.join("src/controllers/billing_controller.rs").exists());
        assert!(!project.0.join("src/models/billing_model.rs").exists());
    }
}
