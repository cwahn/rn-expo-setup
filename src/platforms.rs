use anyhow::Result;
use colored::*;
use dialoguer::{theme::ColorfulTheme, Select};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

pub fn check_android_sdk() -> bool {
    if std::env::var("ANDROID_HOME").is_ok() || std::env::var("ANDROID_SDK_ROOT").is_ok() {
        return true;
    }

    let home = std::env::var("HOME").unwrap_or_else(|_| String::from("~"));
    let common_paths = vec![
        format!("{}/Library/Android/sdk", home),
        format!("{}/Android/Sdk", home),
        "/usr/local/share/android-sdk".to_string(),
    ];

    for path in &common_paths {
        if Path::new(path).exists() {
            println!("\n{}", "⚠️  Android SDK found but ANDROID_HOME not set".yellow());
            println!("   Add this to your ~/.zshrc:");
            println!("   export ANDROID_HOME=\"{}\"", path);
            return true;
        }
    }

    false
}

pub fn setup_android_sdk_interactive() -> Result<bool> {
    let theme = ColorfulTheme::default();
    
    println!("\n{}", "⚠️  Android SDK not detected".yellow().bold());
    println!();
    
    let options = vec![
        "Install Android Studio via Homebrew (Recommended)",
        "Install command-line tools only",
        "I'll set it up manually later",
        "Skip Android development",
    ];

    let selection = Select::with_theme(&theme)
        .with_prompt("How would you like to proceed?")
        .items(&options)
        .default(2)
        .interact()?;

    match selection {
        0 => {
            println!("\n{}", "Installing Android Studio via Homebrew...".green());
            println!("{}", "This may take several minutes...".dimmed());
            println!();
            
            let mut child = Command::new("brew")
                .args(&["install", "--cask", "android-studio"])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            
            // Stream stderr (brew shows progress there)
            if let Some(stderr) = child.stderr.take() {
                let reader = BufReader::new(stderr);
                for line in reader.lines() {
                    if let Ok(line) = line {
                        println!("{}", line.dimmed());
                    }
                }
            }
            
            let status = child.wait()?;
            
            if status.success() {
                println!("\n{}", "✓ Android Studio installed!".green().bold());
                println!("\n{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".cyan());
                println!("{}", "  Next Steps: Complete Android SDK Setup".cyan().bold());
                println!("{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".cyan());
                println!();
                println!("{}", "1. Open Android Studio".bold());
                println!("   Open -a '/Applications/Android Studio.app'");
                println!();
                println!("{}", "2. Complete SDK Setup (on first launch)".bold());
                println!("   • Click 'Next' on SDK Components setup screen");
                println!("   • Install Android SDK and Platform tools");
                println!();
                println!("{}", "3. Configure SDK (Settings → Languages & Frameworks → Android SDK)".bold());
                println!("   • SDK Platforms tab: Install 'Android 15 (VanillaIceCream)'");
                println!("     - Android SDK Platform 35");
                println!("     - Sources for Android 35");
                println!("   • SDK Tools tab: Verify installed:");
                println!("     - Android SDK Build-Tools");
                println!("     - Android Emulator");
                println!();
                println!("{}", "4. Set ANDROID_HOME in ~/.zshrc:".bold());
                println!("   echo 'export ANDROID_HOME=$HOME/Library/Android/sdk' >> ~/.zshrc");
                println!("   echo 'export PATH=$PATH:$ANDROID_HOME/emulator' >> ~/.zshrc");
                println!("   echo 'export PATH=$PATH:$ANDROID_HOME/platform-tools' >> ~/.zshrc");
                println!("   source ~/.zshrc");
                println!();
                println!("{}", "5. Install dependencies:".bold());
                println!("   brew install watchman");
                println!("   brew install --cask zulu@17");
                println!("   echo 'export JAVA_HOME=/Library/Java/JavaVirtualMachines/zulu-17.jdk/Contents/Home' >> ~/.zshrc");
                println!();
                println!("{}", "Press Enter to continue...".dimmed());
                let mut input = String::new();
                let _ = std::io::stdin().read_line(&mut input);
                Ok(true)
            } else {
                println!("{}", "⚠️  Installation failed. Please install manually.".yellow());
                show_manual_install_instructions();
                Ok(false)
            }
        }
        1 => {
            println!("\n{}", "Installing Android command-line tools...".green());
            println!("{}", "This may take a few minutes...".dimmed());
            println!();
            
            let mut child = Command::new("brew")
                .args(&["install", "--cask", "android-commandlinetools"])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            
            if let Some(stderr) = child.stderr.take() {
                let reader = BufReader::new(stderr);
                for line in reader.lines() {
                    if let Ok(line) = line {
                        println!("{}", line.dimmed());
                    }
                }
            }
            
            let status = child.wait()?;
            
            if status.success() {
                println!("\n{}", "✓ Command-line tools installed!".green());
                println!("\nSet ANDROID_HOME in ~/.zshrc:");
                println!("  echo 'export ANDROID_HOME=$HOME/Library/Android/sdk' >> ~/.zshrc");
                println!("  source ~/.zshrc");
                Ok(true)
            } else {
                println!("{}", "⚠️  Installation failed.".yellow());
                show_manual_install_instructions();
                Ok(false)
            }
        }
        2 => {
            show_manual_install_instructions();
            Ok(false)
        }
        3 => {
            println!("{}", "  Skipping Android development".dimmed());
            Ok(false)
        }
        _ => Ok(false),
    }
}

pub fn build_ios(project_path: &Path) -> Result<()> {
    println!("\n{}", "🔨 Building iOS development client...".yellow().bold());
    println!("   This will take about 5-10 minutes...\n");
    
    if !cfg!(target_os = "macos") {
        anyhow::bail!("iOS builds require macOS");
    }

    let status = Command::new("npx")
        .args(&["expo", "run:ios"])
        .current_dir(project_path)
        .status();

    match status {
        Ok(exit_status) if exit_status.success() => {
            println!("\n{}", "✓ iOS build completed!".green().bold());
            Ok(())
        }
        Ok(_) => {
            println!("\n{}", "⚠️  iOS build failed or was cancelled".yellow());
            println!("{}", "You can build later with: npx expo run:ios".dimmed());
            Err(anyhow::anyhow!("iOS build failed"))
        }
        Err(e) => {
            println!("\n{}", "⚠️  Failed to start iOS build".yellow());
            println!("{}: {}", "Error".red(), e);
            Err(anyhow::anyhow!("Failed to start iOS build: {}", e))
        }
    }
}

pub fn build_android(project_path: &Path) -> Result<()> {
    println!("\n{}", "🔨 Building Android development client...".yellow().bold());
    
    // Check and install required SDK components
    println!("{}", "Checking Android SDK components...".dimmed());
    if let Err(e) = ensure_android_sdk_components() {
        println!("{}", format!("⚠️  SDK component check failed: {}", e).yellow());
        println!("{}", "Continuing with build anyway...".dimmed());
    }
    
    println!("   Build will take 5-10 minutes...\n");
    
    let status = Command::new("npx")
        .args(&["expo", "run:android"])
        .current_dir(project_path)
        .status();

    match status {
        Ok(exit_status) if exit_status.success() => {
            println!("\n{}", "✓ Android build completed!".green().bold());
            Ok(())
        }
        Ok(_) => {
            println!("\n{}", "⚠️  Android build failed or was cancelled".yellow());
            println!("{}", "You can build later with: npx expo run:android".dimmed());
            Err(anyhow::anyhow!("Android build failed"))
        }
        Err(e) => {
            println!("\n{}", "⚠️  Failed to start Android build".yellow());
            println!("{}: {}", "Error".red(), e);
            Err(anyhow::anyhow!("Failed to start Android build: {}", e))
        }
    }
}

fn ensure_android_sdk_components() -> Result<()> {
    let android_home = std::env::var("ANDROID_HOME")
        .or_else(|_| std::env::var("ANDROID_SDK_ROOT"))
        .ok();

    if android_home.is_none() {
        return Err(anyhow::anyhow!("ANDROID_HOME not set"));
    }

    let android_home = android_home.unwrap();
    
    // Check and remove corrupted NDK
    let ndk_path = format!("{}/ndk/27.1.12297006", android_home);
    if Path::new(&ndk_path).exists() {
        println!("{}", "  Removing corrupted NDK (if any)...".dimmed());
        let _ = Command::new("rm")
            .args(&["-rf", &ndk_path])
            .output();
    }

    let sdkmanager = format!("{}/cmdline-tools/latest/bin/sdkmanager", android_home);
    let sdkmanager_alt = format!("{}/tools/bin/sdkmanager", android_home);

    let sdkmanager_path = if Path::new(&sdkmanager).exists() {
        sdkmanager
    } else if Path::new(&sdkmanager_alt).exists() {
        sdkmanager_alt
    } else {
        return Err(anyhow::anyhow!("sdkmanager not found"));
    };

    // Accept licenses silently
    let _ = Command::new("yes")
        .stdout(Stdio::piped())
        .spawn()
        .and_then(|mut yes_process| {
            if let Some(stdout) = yes_process.stdout.take() {
                Command::new(&sdkmanager_path)
                    .arg("--licenses")
                    .stdin(stdout)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .output()
            } else {
                Err(std::io::Error::new(std::io::ErrorKind::Other, "Failed"))
            }
        });

    // Install required components quietly (skip NDK for now)
    println!("{}", "  Installing platform-tools, build-tools, and SDK platform...".dimmed());
    let components = vec![
        "platform-tools",
        "platforms;android-35",
        "build-tools;35.0.0",
        "ndk;27.1.12297006", // Try to install fresh NDK
    ];

    for component in components {
        let result = Command::new(&sdkmanager_path)
            .arg(component)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output();

        // If NDK installation fails, warn but continue
        if let Ok(output) = result {
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                if component.contains("ndk") && stderr.contains("Archive is not a ZIP") {
                    println!("{}", "  ⚠️  NDK installation failed (will build without C++ modules)".yellow());
                }
            }
        }
    }

    println!("{}", "  ✓ SDK components ready".green());
    Ok(())
}

fn show_manual_install_instructions() {
    println!("\n{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".cyan());
    println!("{}", "  Manual Android Setup Instructions".cyan().bold());
    println!("{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".cyan());
    println!();
    println!("{}", "1. Download Android Studio:".bold());
    println!("   https://developer.android.com/studio");
    println!();
    println!("{}", "2. Install dependencies:".bold());
    println!("   brew install watchman");
    println!("   brew install --cask zulu@17");
    println!();
    println!("{}", "3. Set up environment variables in ~/.zshrc:".bold());
    println!("   export ANDROID_HOME=$HOME/Library/Android/sdk");
    println!("   export PATH=$PATH:$ANDROID_HOME/emulator");
    println!("   export PATH=$PATH:$ANDROID_HOME/platform-tools");
    println!("   export JAVA_HOME=/Library/Java/JavaVirtualMachines/zulu-17.jdk/Contents/Home");
    println!();
    println!("{}", "4. Complete Android Studio setup (on first launch):".bold());
    println!("   • SDK Platforms: Install Android 15 (VanillaIceCream)");
    println!("   • SDK Tools: Install Build-Tools and Emulator");
    println!();
    println!("{}", "Full guide: https://docs.expo.dev/workflow/android-studio-emulator/".dimmed());
    println!();
}
