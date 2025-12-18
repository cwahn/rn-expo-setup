use anyhow::{Context, Result};
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use std::fs;
use std::path::Path;
use std::process::Command;
use crate::config::ProjectConfig;
use crate::templates;

pub fn create_project(config: &ProjectConfig, project_dir: &str) -> Result<()> {
    let pb = ProgressBar::new(10);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("█▓░"),
    );

    println!("\n{}", "📦 Creating project...".green().bold());
    
    // Step 1: Create Expo app
    pb.set_message("Creating Expo app...");
    run_command("npx", &["create-expo-app@latest", project_dir, "--template", "blank"])?;
    pb.inc(1);

    let project_path = Path::new(project_dir);

    // Step 2: Install expo-dev-client
    pb.set_message("Installing expo-dev-client...");
    run_command_in_dir(project_path, "npx", &["expo", "install", "expo-dev-client"])?;
    pb.inc(1);

    // Step 3: Install TypeScript
    pb.set_message("Installing TypeScript...");
    run_command_in_dir(
        project_path,
        "npm",
        &["install", "--save-dev", "typescript", "@types/react", "@types/react-native"],
    )?;
    pb.inc(1);

    // Step 4: Install react-native-safe-area-context
    pb.set_message("Installing react-native-safe-area-context...");
    run_command_in_dir(
        project_path,
        "npx",
        &["expo", "install", "react-native-safe-area-context"],
    )?;
    pb.inc(1);

    // Step 5: Install expo-system-ui
    pb.set_message("Installing expo-system-ui...");
    run_command_in_dir(
        project_path,
        "npx",
        &["expo", "install", "expo-system-ui"],
    )?;
    pb.inc(1);

    // Step 6: Install web dependencies if needed
    if config.platforms.contains(&"web".to_string()) {
        pb.set_message("Installing web dependencies...");
        run_command_in_dir(
            project_path,
            "npx",
            &["expo", "install", "react-dom", "react-native-web"],
        )?;
        run_command_in_dir(
            project_path,
            "npm",
            &["install", "--save-dev", "babel-preset-expo"],
        )?;
    }
    pb.inc(1);

    // Step 7: Update app.json
    pb.set_message("Configuring app.json...");
    update_app_json(project_path, config)?;
    pb.inc(1);

    // Step 8: Update package.json
    pb.set_message("Updating package.json...");
    update_package_json(project_path)?;
    pb.inc(1);

    // Step 9: Create App.tsx and components
    pb.set_message("Creating App.tsx and components...");
    templates::create_app_tsx(project_path)?;
    templates::create_components(project_path)?;
    pb.inc(1);

    // Step 10: Create tsconfig.json
    pb.set_message("Creating tsconfig.json...");
    templates::create_tsconfig(project_path)?;
    pb.inc(1);

    pb.finish_with_message("Project setup complete!");
    Ok(())
}

fn run_command(cmd: &str, args: &[&str]) -> Result<()> {
    let output = Command::new(cmd)
        .args(args)
        .output()
        .context(format!("Failed to execute: {} {}", cmd, args.join(" ")))?;

    if !output.status.success() {
        anyhow::bail!(
            "Command failed: {} {}\n{}",
            cmd,
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    Ok(())
}

fn run_command_in_dir(dir: &Path, cmd: &str, args: &[&str]) -> Result<()> {
    let output = Command::new(cmd)
        .current_dir(dir)
        .args(args)
        .output()
        .context(format!("Failed to execute: {} {}", cmd, args.join(" ")))?;

    if !output.status.success() {
        anyhow::bail!(
            "Command failed: {} {}\n{}",
            cmd,
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    Ok(())
}

fn update_app_json(project_path: &Path, config: &ProjectConfig) -> Result<()> {
    let app_json_path = project_path.join("app.json");
    let content = fs::read_to_string(&app_json_path)?;
    let mut app_json: serde_json::Value = serde_json::from_str(&content)?;

    if let Some(expo) = app_json.get_mut("expo") {
        expo["name"] = serde_json::json!(config.name);
        expo["slug"] = serde_json::json!(config.name.to_lowercase());
        expo["ios"] = serde_json::json!({
            "bundleIdentifier": config.bundle_id,
            "supportsTablet": true
        });
        expo["android"] = serde_json::json!({
            "package": config.package_name,
            "adaptiveIcon": {
                "foregroundImage": "./assets/adaptive-icon.png",
                "backgroundColor": "#ffffff"
            }
        });
        expo["plugins"] = serde_json::json!(["expo-dev-client"]);
    }

    fs::write(&app_json_path, serde_json::to_string_pretty(&app_json)?)?;
    Ok(())
}

fn update_package_json(project_path: &Path) -> Result<()> {
    let package_json_path = project_path.join("package.json");
    let content = fs::read_to_string(&package_json_path)?;
    let mut package_json: serde_json::Value = serde_json::from_str(&content)?;

    if let Some(scripts) = package_json.get_mut("scripts") {
        scripts["ios:dev"] = serde_json::json!("expo run:ios");
        scripts["android:dev"] = serde_json::json!("expo run:android");
        scripts["web"] = serde_json::json!("expo start --web");
    }

    fs::write(
        &package_json_path,
        serde_json::to_string_pretty(&package_json)?,
    )?;
    Ok(())
}
