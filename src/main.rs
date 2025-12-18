mod config;
mod platforms;
mod project;
mod templates;

use anyhow::Result;
use clap::Parser;
use colored::*;
use dialoguer::{theme::ColorfulTheme, Input, MultiSelect, Select};
use std::fs;
use std::path::Path;
use std::process::Command;

use config::ProjectConfig;
use platforms::{build_android, build_ios, check_android_sdk, setup_android_sdk_interactive};
use project::create_project;

#[derive(Parser)]
#[command(name = "expo-dev-setup")]
#[command(about = "Automated Expo Development Build Setup", long_about = None)]
struct Cli {
    /// Project name (skip interactive mode)
    #[arg(short, long)]
    name: Option<String>,

    /// Skip all interactive prompts and use defaults
    #[arg(short, long)]
    yes: bool,
}

/// Main state machine states
#[derive(Debug)]
enum AppState {
    Welcome,
    ConfigureProject,
    CheckPlatforms,
    CreateProject,
    BuildPlatforms,
    PostSetup,
    Complete,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut config = ProjectConfig::default();
    let mut selected_builds: Vec<String> = Vec::new();

    // Check if project already exists
    let (mut state, _existing_project) = if let Some(name) = &cli.name {
        let project_dir = format!("/Users/chanwooahn/Documents/dev/ts/rn-expo-dev-manual-dev/{}", name);
        if Path::new(&project_dir).exists() {
            // Load existing project configuration
            match load_existing_project(name, &project_dir) {
                Ok(loaded_config) => {
                    config = loaded_config;
                    println!();
                    println!("{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".bright_yellow());
                    println!("{}", "🔄  Existing Project Detected".bright_yellow().bold());
                    println!("{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".bright_yellow());
                    println!("  {} {}", "Project:".bold(), config.name.cyan());
                    println!("  {} {}", "Location:".bold(), project_dir);
                    println!("  {} {}", "Platforms:".bold(), config.platforms.join(", ").green());
                    println!("{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".bright_yellow());
                    println!();
                    println!("{}", "Skipping project creation, jumping to post-setup...".dimmed());
                    (AppState::PostSetup, true)
                }
                Err(_) => {
                    println!("{}", "⚠️  Project exists but couldn't load config. Creating fresh...".yellow());
                    (AppState::Welcome, false)
                }
            }
        } else {
            (AppState::Welcome, false)
        }
    } else {
        (AppState::Welcome, false)
    };

    loop {
        state = match state {
            AppState::Welcome => {
                if !cli.yes {
                    show_welcome();
                }
                AppState::ConfigureProject
            }

            AppState::ConfigureProject => {
                if let Some(name) = &cli.name {
                    config.name = name.clone();
                    config.bundle_id = format!("com.mycompany.{}", name.to_lowercase());
                    config.package_name = config.bundle_id.clone();
                    config.platforms = vec!["ios".to_string(), "android".to_string(), "web".to_string()];
                } else {
                    // Interactive configuration
                    config.name = get_project_name()?;
                    let (bundle_id, package_name) = get_bundle_identifiers(&config.name)?;
                    config.bundle_id = bundle_id;
                    config.package_name = package_name;
                    config.platforms = get_platforms()?;
                }

                let project_dir = config.project_dir();

                if !cli.yes {
                    show_config_summary(&config, &project_dir);
                }

                AppState::CheckPlatforms
            }

            AppState::CheckPlatforms => {
                // Check Android SDK if Android is selected
                if config.platforms.contains(&"android".to_string()) {
                    if !check_android_sdk() {
                        println!();
                        if !cli.yes {
                            setup_android_sdk_interactive()?;
                        } else {
                            println!("{}", "⚠️  Android SDK not found. Skipping Android build.".yellow());
                            config.platforms.retain(|p| p != "android");
                        }
                    }
                }

                // Determine which platforms to build initially
                selected_builds = config.platforms.clone();
                selected_builds.retain(|p| p != "web"); // Web doesn't need initial build

                AppState::CreateProject
            }

            AppState::CreateProject => {
                let project_dir = config.project_dir();
                
                println!();
                println!("{}", "═══════════════════════════════════════════════════════".yellow());
                println!("{}", "  Creating Expo Project".yellow().bold());
                println!("{}", "═══════════════════════════════════════════════════════".yellow());
                
                create_project(&config, &project_dir)?;

                if !selected_builds.is_empty() {
                    AppState::BuildPlatforms
                } else {
                    AppState::PostSetup
                }
            }

            AppState::BuildPlatforms => {
                let project_dir = config.project_dir();
                let project_path = Path::new(&project_dir);

                println!();
                println!("{}", "═══════════════════════════════════════════════════════".cyan());
                println!("{}", "  Building Development Clients".cyan().bold());
                println!("{}", "═══════════════════════════════════════════════════════".cyan());
                println!();
                println!("{}", "This will build development clients for:".bold());
                for platform in &selected_builds {
                    println!("  • {}", platform.to_uppercase().green());
                }
                println!();

                let mut build_failures = Vec::new();

                for platform in &selected_builds {
                    match platform.as_str() {
                        "ios" => {
                            if let Err(e) = build_ios(project_path) {
                                build_failures.push(format!("iOS: {}", e));
                            }
                        }
                        "android" => {
                            if let Err(e) = build_android(project_path) {
                                build_failures.push(format!("Android: {}", e));
                            }
                        }
                        _ => {}
                    }
                }

                if !build_failures.is_empty() {
                    println!();
                    println!("{}", "═══════════════════════════════════════════════════════".yellow());
                    println!("{}", "  Build Summary".yellow().bold());
                    println!("{}", "═══════════════════════════════════════════════════════".yellow());
                    for failure in &build_failures {
                        println!("  {} {}", "⚠️".yellow(), failure);
                    }
                    println!();
                    println!("{}", "You can build later using:".dimmed());
                    if build_failures.iter().any(|f| f.starts_with("iOS")) {
                        println!("  npx expo run:ios");
                    }
                    if build_failures.iter().any(|f| f.starts_with("Android")) {
                        println!("  npx expo run:android");
                    }
                    println!("{}", "═══════════════════════════════════════════════════════".yellow());
                }

                AppState::PostSetup
            }

            AppState::PostSetup => {
                let project_dir = config.project_dir();
                show_success(&config, &project_dir);

                if cli.yes {
                    show_instructions(&project_dir, &config.platforms);
                    AppState::Complete
                } else {
                    match post_setup_menu()? {
                        PostSetupAction::StartDevServer => {
                            start_dev_server(&project_dir)?;
                            AppState::PostSetup
                        }
                        PostSetupAction::ShowInstructions => {
                            show_instructions(&project_dir, &config.platforms);
                            AppState::PostSetup
                        }
                        PostSetupAction::Exit => AppState::Complete,
                    }
                }
            }

            AppState::Complete => {
                println!();
                println!("{}", "👋 Goodbye!".green());
                println!();
                break;
            }
        };
    }

    Ok(())
}

fn start_dev_server(project_dir: &str) -> Result<()> {
    println!("\n{}", "🚀 Starting development server...".green().bold());
    println!("{}", "Press Ctrl+C to stop the server".dimmed());
    println!();

    let status = Command::new("npx")
        .args(&["expo", "start", "--dev-client"])
        .current_dir(project_dir)
        .status()?;

    if !status.success() {
        anyhow::bail!("Failed to start development server");
    }

    Ok(())
}

fn load_existing_project(name: &str, project_dir: &str) -> Result<ProjectConfig> {
    // Try to read app.json to get configuration
    let app_json_path = Path::new(project_dir).join("app.json");
    
    if !app_json_path.exists() {
        anyhow::bail!("app.json not found");
    }

    let content = fs::read_to_string(&app_json_path)?;
    let app_json: serde_json::Value = serde_json::from_str(&content)?;

    let mut config = ProjectConfig::default();
    config.name = name.to_string();

    if let Some(expo) = app_json.get("expo") {
        if let Some(ios) = expo.get("ios") {
            if let Some(bundle_id) = ios.get("bundleIdentifier") {
                config.bundle_id = bundle_id.as_str().unwrap_or_default().to_string();
            }
        }
        if let Some(android) = expo.get("android") {
            if let Some(package) = android.get("package") {
                config.package_name = package.as_str().unwrap_or_default().to_string();
            }
        }
    }

    // Detect platforms from directory structure
    let mut platforms = Vec::new();
    if Path::new(project_dir).join("ios").exists() {
        platforms.push("ios".to_string());
    }
    if Path::new(project_dir).join("android").exists() {
        platforms.push("android".to_string());
    }
    // Web is always available
    platforms.push("web".to_string());
    
    config.platforms = platforms;

    Ok(config)
}

// UI Functions
fn show_welcome() {
    print!("\x1B[2J\x1B[1;1H");
    println!("{}", "═══════════════════════════════════════════════════════".bright_blue().bold());
    println!("{}", "   🚀 Expo Development Build Setup Tool".bright_blue().bold());
    println!("{}", "═══════════════════════════════════════════════════════".bright_blue().bold());
    println!();
}

fn get_project_name() -> Result<String> {
    let theme = ColorfulTheme::default();
    
    println!("{}", "Step 1: Project Configuration".yellow().bold());
    println!();

    let name = Input::with_theme(&theme)
        .with_prompt("Project name")
        .default("MyExpoApp".to_string())
        .interact_text()?;

    Ok(name)
}

fn get_bundle_identifiers(project_name: &str) -> Result<(String, String)> {
    let theme = ColorfulTheme::default();
    let default_bundle = format!("com.mycompany.{}", project_name.to_lowercase());

    let bundle_id = Input::with_theme(&theme)
        .with_prompt("iOS Bundle Identifier")
        .default(default_bundle.clone())
        .interact_text()?;

    let package_name = Input::with_theme(&theme)
        .with_prompt("Android Package Name")
        .default(bundle_id.clone())
        .interact_text()?;

    Ok((bundle_id, package_name))
}

fn get_platforms() -> Result<Vec<String>> {
    let theme = ColorfulTheme::default();
    
    println!();
    println!("{}", "Step 2: Platform Selection".yellow().bold());
    println!("{}", "Use Space to select/deselect, Enter to confirm".dimmed());
    println!();

    let platforms = vec!["iOS", "Android", "Web"];
    let platform_selection = MultiSelect::with_theme(&theme)
        .with_prompt("Select target platforms")
        .items(&platforms)
        .defaults(&[true, true, true])
        .interact()?;

    if platform_selection.is_empty() {
        anyhow::bail!("You must select at least one platform");
    }

    let selected: Vec<String> = platform_selection
        .iter()
        .map(|&i| platforms[i].to_lowercase())
        .collect();

    Ok(selected)
}

fn show_config_summary(config: &ProjectConfig, project_dir: &str) {
    println!();
    println!("{}", "═══════════════════════════════════════════════════════".bright_green());
    println!("{}", "  Configuration Summary".bright_green().bold());
    println!("{}", "═══════════════════════════════════════════════════════".bright_green());
    println!("  {} {}", "Project Name:".bold(), config.name.cyan());
    println!("  {} {}", "Directory:".bold(), project_dir);
    println!("  {} {}", "iOS Bundle ID:".bold(), config.bundle_id);
    println!("  {} {}", "Android Package:".bold(), config.package_name);
    println!("  {} {}", "Platforms:".bold(), config.platforms.join(", "));
    println!("  {} {}", "TypeScript:".bold(), "Yes (always enabled)".green());
    println!("{}", "═══════════════════════════════════════════════════════".bright_green());
    println!();
}

#[derive(Debug)]
enum PostSetupAction {
    StartDevServer,
    ShowInstructions,
    Exit,
}

fn post_setup_menu() -> Result<PostSetupAction> {
    let theme = ColorfulTheme::default();
    
    println!();
    println!("{}", "═══════════════════════════════════════════════════════".cyan());
    println!("{}", "  What would you like to do next?".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════════════".cyan());
    println!();

    let options = vec![
        "🚀 Start development server",
        "📖 Show setup instructions",
        "✅ Exit",
    ];

    let selection = Select::with_theme(&theme)
        .items(&options)
        .default(0)
        .interact()?;

    Ok(match selection {
        0 => PostSetupAction::StartDevServer,
        1 => PostSetupAction::ShowInstructions,
        2 => PostSetupAction::Exit,
        _ => PostSetupAction::Exit,
    })
}

fn show_instructions(project_dir: &str, platforms: &[String]) {
    println!();
    println!("{}", "═══════════════════════════════════════════════════════".yellow());
    println!("{}", "  Setup Instructions".yellow().bold());
    println!("{}", "═══════════════════════════════════════════════════════".yellow());
    println!();
    println!("{}", "Navigate to project:".bold());
    println!("  cd {}", project_dir);
    println!();
    println!("{}", "Start development server:".bold());
    println!("  npx expo start --dev-client");
    println!();

    if platforms.contains(&"web".to_string()) {
        println!("{}", "Web:".green().bold());
        println!("  Press 'w' → Opens instantly in browser");
        println!();
    }

    if platforms.contains(&"ios".to_string()) {
        println!("{}", "iOS:".green().bold());
        println!("  Press 'i' → Launches in iOS simulator");
        println!("  (Development client was pre-built)");
        println!();
    }

    if platforms.contains(&"android".to_string()) {
        println!("{}", "Android:".green().bold());
        println!("  Press 'a' → Launches in Android emulator");
        println!("  (Development client was pre-built)");
        println!();
    }

    println!("{}", "Press Enter to continue...".dimmed());
    let mut input = String::new();
    let _ = std::io::stdin().read_line(&mut input);
}

fn show_success(config: &ProjectConfig, project_dir: &str) {
    println!();
    println!("{}", "═══════════════════════════════════════════════════════".bright_green().bold());
    println!("{}", "  ✅ Project Created Successfully!".bright_green().bold());
    println!("{}", "═══════════════════════════════════════════════════════".bright_green().bold());
    println!();
    println!("  {} {}", "Project:".bold(), config.name.cyan());
    println!("  {} {}", "Location:".bold(), project_dir);
    println!("  {} {}", "Platforms:".bold(), config.platforms.join(", ").green());
    println!();
}
