# Mobile App Build Guide

This guide covers building the Malaga Bike Lanes app for iOS and Android using Dioxus mobile support with webview.

## Overview

The app uses Dioxus 0.7's mobile feature, which renders the UI in a native webview on both iOS and Android platforms. The existing web-based code (MapLibre GL JS, geolocation APIs, etc.) works seamlessly in mobile webviews.

## Prerequisites

### General Requirements
- Rust (latest stable version)
- Dioxus CLI: `cargo install dioxus-cli`
- Git

### iOS Requirements
- macOS with Xcode installed
- Xcode Command Line Tools: `xcode-select --install`
- iOS Simulator or physical iOS device
- Valid Apple Developer account (for device deployment)

### Android Requirements
- Android Studio (for SDK and tools)
- Android SDK (API level 24 or higher)
- Android NDK
- Java Development Kit (JDK) 11 or higher

## Initial Setup

### 1. Install Dioxus CLI

```bash
cargo install dioxus-cli
```

### 2. Install Mobile Targets

#### For iOS:
```bash
rustup target add aarch64-apple-ios      # For physical devices
rustup target add aarch64-apple-ios-sim  # For M1/M2 simulators
rustup target add x86_64-apple-ios       # For Intel simulators
```

#### For Android:
```bash
rustup target add aarch64-linux-android   # ARM64 devices (most common)
rustup target add armv7-linux-androideabi # ARM32 devices
rustup target add x86_64-linux-android    # x86_64 emulators
rustup target add i686-linux-android      # x86 emulators
```

### 3. Configure Android NDK (Android only)

Set the `ANDROID_NDK_HOME` environment variable:

```bash
export ANDROID_NDK_HOME=/path/to/android/ndk
```

Add to your `~/.bashrc` or `~/.zshrc` for persistence.

## Building for iOS

### Development Build

```bash
dx build --platform ios
```

This creates a debug build in the `dist/` directory.

### Running on iOS Simulator

```bash
dx serve --platform ios --device simulator
```

### Running on Physical Device

1. Build the app:
```bash
dx build --platform ios --release
```

2. Open the generated Xcode project in `dist/ios/`:
```bash
open dist/ios/MalagaBike.xcodeproj
```

3. In Xcode:
   - Select your development team
   - Select your target device
   - Click Run (⌘R)

### iOS Release Build

```bash
dx build --platform ios --release
```

The release build will be optimized for size and performance.

## Building for Android

### Development Build

```bash
dx build --platform android
```

### Running on Android Emulator

1. Start an Android emulator from Android Studio
2. Run:
```bash
dx serve --platform android
```

### Running on Physical Device

1. Enable USB debugging on your Android device
2. Connect via USB
3. Verify connection:
```bash
adb devices
```
4. Run:
```bash
dx serve --platform android
```

### Android Release Build

```bash
dx build --platform android --release
```

To create a signed APK for distribution:

1. Generate a keystore (first time only):
```bash
keytool -genkey -v -keystore my-release-key.keystore -alias malaga-bike -keyalg RSA -keysize 2048 -validity 10000
```

2. Build and sign:
```bash
dx build --platform android --release
cd dist/android
./gradlew assembleRelease
```

The signed APK will be in `dist/android/app/build/outputs/apk/release/`.

## App Permissions

### iOS
The app requests the following capabilities:
- **Location Services**: Required for tracking user location while riding

Users will see a permission prompt on first launch.

### Android
The app requests the following permissions in `AndroidManifest.xml`:
- `INTERNET`: Required for loading map tiles and bike lane data
- `ACCESS_NETWORK_STATE`: For checking network connectivity
- `ACCESS_COARSE_LOCATION`: For approximate location
- `ACCESS_FINE_LOCATION`: For precise GPS location

Users will see permission prompts on first launch.

## Platform-Specific Notes

### iOS
- Minimum supported version: iOS 13.0
- The app uses WKWebView (Apple's modern webview)
- MapLibre GL JS and all web APIs work natively in WKWebView
- Geolocation requires location permission prompt

### Android
- Minimum SDK: 24 (Android 7.0)
- Target SDK: 34 (Android 14)
- The app uses Android System WebView
- MapLibre GL JS and all web APIs work in the system webview
- Geolocation requires runtime permissions

## Troubleshooting

### iOS Build Issues

**Error: "Command Line Tools not found"**
```bash
xcode-select --install
```

**Error: "No provisioning profile found"**
- Open Xcode
- Go to Preferences > Accounts
- Add your Apple ID
- Select your team in the project settings

### Android Build Issues

**Error: "NDK not found"**
```bash
export ANDROID_NDK_HOME=/path/to/android-sdk/ndk/[version]
```

**Error: "SDK location not found"**
Create `local.properties` in the Android project:
```properties
sdk.dir=/path/to/android-sdk
```

**Gradle build fails**
```bash
cd dist/android
./gradlew clean
./gradlew build
```

## App Icons

To add custom app icons, create icon files and update the `icon` array in `Dioxus.toml`:

```toml
[bundle]
icon = [
    "assets/icon-16.png",
    "assets/icon-32.png",
    "assets/icon-128.png",
    "assets/icon-256.png",
    "assets/icon-512.png",
]
```

Dioxus will automatically generate platform-specific icon sets from these source images.

## Development Workflow

1. **Test on Web First**: Use `dx serve` to quickly iterate on features
2. **Test on Mobile**: Once stable, test on iOS/Android simulators
3. **Device Testing**: Test on physical devices before release
4. **Release**: Build release versions with optimizations

## Performance Considerations

- The app uses release profile optimizations (see `Cargo.toml`)
- MapLibre GL JS is loaded from CDN (cached by webview)
- GeoJSON data is bundled with the app for offline access
- CSS and JavaScript are inlined for faster loading

## Resources

- [Dioxus Documentation](https://dioxuslabs.com/)
- [Dioxus Mobile Guide](https://dioxuslabs.com/learn/0.6/guide/platforms/mobile)
- [MapLibre GL JS](https://maplibre.org/)
