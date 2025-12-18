# Expo Development Build Setup CLI

A Rust CLI tool to automate the setup of Expo projects with custom development builds (not Expo Go).

## Features

- ✨ Interactive project configuration
- 📱 Support for iOS, Android, and Web platforms
- 🔧 Automatic dependency installation
- 🎨 Pre-configured components and structure
- ⚡ Fast setup with progress indicators
- 🎯 TypeScript support

## Installation

```bash
cd expo-cli
cargo build --release
```

The binary will be available at `target/release/expo-dev-setup`

## Usage

### Interactive Mode (Recommended)

```bash
./target/release/expo-dev-setup
```

This will prompt you for:
- Project name
- iOS Bundle Identifier
- Android Package Name
- Target platforms (iOS/Android/Web)
- TypeScript preference

### Quick Mode

```bash
# Use defaults with custom name
./target/release/expo-dev-setup --name MyApp

# Skip all prompts (use all defaults)
./target/release/expo-dev-setup --name MyApp --yes

# Specify output directory
./target/release/expo-dev-setup --name MyApp --dir ./my-projects/MyApp
```

## What It Creates

The CLI automatically:

1. Creates an Expo app with blank template
2. Installs `expo-dev-client` for custom native builds
3. Installs web dependencies (`react-dom`, `react-native-web`, `babel-preset-expo`)
4. Configures `app.json` with your bundle IDs and plugins
5. Updates `package.json` with convenient scripts
6. Creates a starter `App.tsx` with platform detection
7. Generates reusable components (`Card`, `Button`)
8. Sets up proper directory structure

## Generated Project Structure

```
your-project/
├── App.tsx
├── app.json
├── package.json
└── src/
    └── components/
        ├── Card.tsx
        ├── Button.tsx
        └── index.ts
```

## Running the Generated Project

```bash
cd your-project-name

# Start development server
npx expo start --dev-client

# Build and run on iOS
npm run ios:dev

# Build and run on Android
npm run android:dev

# Run web
npm run web
```

## Requirements

- Node.js (14 or higher)
- npm or yarn
- Xcode (for iOS development)
- Android Studio (for Android development)
- Rust and Cargo (to build the CLI)

## Development

```bash
# Run in debug mode
cargo run -- --name TestApp

# Build optimized binary
cargo build --release

# Run tests
cargo test
```

## Options

```
Usage: expo-dev-setup [OPTIONS]

Options:
  -n, --name <NAME>  Project name
  -d, --dir <DIR>    Project directory (defaults to current directory)
  -y, --yes          Skip interactive prompts and use defaults
  -h, --help         Print help
```
