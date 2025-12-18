# Quick Start Guide

## Installation

```bash
cd expo-cli
./install.sh
```

Or manually:
```bash
cargo build --release
```

## Usage

### 1. Quick Setup (Recommended for Testing)

```bash
expo-dev-setup --name MyApp --yes
```

This creates a project with default settings:
- Name: MyApp
- Bundle ID: com.mycompany.myapp
- Platforms: iOS, Android, Web
- TypeScript: Yes

### 2. Interactive Setup (Recommended for Production)

```bash
expo-dev-setup
```

You'll be prompted for:
```
? Project name: MyAwesomeApp
? iOS Bundle Identifier: com.company.myawesomeapp
? Android Package Name: com.company.myawesomeapp
? Select platforms: [x] iOS [x] Android [x] Web
? Use TypeScript?: Yes
```

### 3. Custom Directory

```bash
expo-dev-setup --name MyApp --dir ~/Projects/MyApp --yes
```

## Running Your Project

### Development Mode (Recommended)

```bash
cd MyApp
npx expo start --dev-client
```

Then:
- Press `i` for iOS simulator
- Press `a` for Android emulator
- Press `w` for web browser

**Note**: First run will build the development client (takes 2-5 minutes)

### Platform-Specific Commands

```bash
# iOS
npm run ios:dev

# Android
npm run android:dev

# Web
npm run web
```

## What Gets Created

```
MyApp/
├── App.tsx                    # Main app with Platform detection
├── app.json                   # Expo config with dev-client plugin
├── package.json               # Dependencies & scripts
└── src/
    └── components/
        ├── Card.tsx           # Reusable card component
        ├── Button.tsx         # Reusable button component
        └── index.ts           # Component exports
```

## Features of Generated App

### 🎯 Platform Detection
Shows current platform (iOS/Android/Web) and version

### 🔢 Counter Demo
Interactive counter with increment and reset buttons

### 📋 Features List
- Custom Native Modules
- Over-the-Air Updates
- Fast Refresh
- Native Debugging

## Customization

### Change Bundle IDs

Edit `app.json`:
```json
{
  "expo": {
    "ios": {
      "bundleIdentifier": "com.yourcompany.yourapp"
    },
    "android": {
      "package": "com.yourcompany.yourapp"
    }
  }
}
```

### Add More Platforms

Platforms are already configured! Just use the appropriate command:
- iOS: `npm run ios:dev`
- Android: `npm run android:dev`
- Web: `npm run web`

### Add Custom Native Modules

Since you're using `expo-dev-client`, you can:

1. Install any native module:
   ```bash
   npx expo install react-native-camera
   ```

2. Rebuild development client:
   ```bash
   npm run ios:dev  # or android:dev
   ```

## Troubleshooting

### "Command not found: expo-dev-setup"

Add to PATH:
```bash
export PATH="$PATH:/path/to/expo-cli/target/release"
```

Or create alias:
```bash
alias expo-dev-setup='/path/to/expo-cli/target/release/expo-dev-setup'
```

### "Failed to execute: npx create-expo-app"

Make sure Node.js and npm are installed:
```bash
node --version  # Should be 14+
npm --version
```

### Development Client Won't Build

1. For iOS: Open Xcode and accept license agreements
2. For Android: Open Android Studio and install SDK tools

### Web Build Errors

The CLI already installs:
- react-dom
- react-native-web
- babel-preset-expo

If you still get errors, try:
```bash
rm -rf node_modules package-lock.json
npm install
```

## Advanced Usage

### Environment Variables

Create `.env` file:
```bash
API_URL=https://api.example.com
API_KEY=your-key-here
```

Install expo-constants:
```bash
npx expo install expo-constants
```

### EAS Build (Production)

```bash
npm install -g eas-cli
eas login
eas build:configure
eas build --platform ios
```

## Next Steps

1. ✅ Modify [App.tsx](App.tsx) with your app logic
2. ✅ Add more components in `src/components/`
3. ✅ Install additional libraries as needed
4. ✅ Configure app icon and splash screen
5. ✅ Set up EAS Build for production

## Resources

- [Expo Documentation](https://docs.expo.dev/)
- [Development Builds](https://docs.expo.dev/development/introduction/)
- [EAS Build](https://docs.expo.dev/build/introduction/)
- [React Native](https://reactnative.dev/)

## Support

For issues with this CLI tool, check:
- [README.md](README.md) - Full documentation
- [TEST_REPORT.md](TEST_REPORT.md) - Test results

For Expo-related issues:
- [Expo Forums](https://forums.expo.dev/)
- [Expo Discord](https://chat.expo.dev/)
