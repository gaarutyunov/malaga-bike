# Building for iOS

This guide explains how to build and run the Malaga Bike Lanes app on iOS devices.

## Prerequisites

1. **macOS** - iOS development requires a Mac
2. **Xcode** - Install from the Mac App Store
3. **Dioxus CLI** - Install with: `cargo install dioxus-cli`
4. **Rust toolchain** - With iOS targets:
   ```bash
   rustup target add aarch64-apple-ios      # For physical devices
   rustup target add aarch64-apple-ios-sim  # For simulator
   ```

## Configuration

Before building, update `Dioxus.toml` with your Apple Developer Team ID:

```toml
[ios]
development_team = "YOUR_TEAM_ID"  # Replace with your team ID
```

To find your Team ID:
1. Open Xcode
2. Go to Preferences → Accounts
3. Select your Apple ID
4. Your Team ID is shown next to your team name

## Building for iOS

### Option 1: Build and Run on Simulator (Recommended for Testing)

```bash
# Build and launch in iOS Simulator
dx build --platform ios
dx serve --platform ios
```

The Dioxus CLI will:
1. Compile the Rust code to WebAssembly
2. Generate an Xcode project
3. Build the iOS app
4. Launch it in the iOS Simulator

### Option 2: Build for Physical Device

```bash
# Build for physical iOS device
dx build --platform ios --release
```

Then:
1. Open the generated Xcode project in `target/ios/`
2. Connect your iOS device via USB
3. Select your device in Xcode
4. Click Run (⌘R)

## Project Structure

When building for iOS, Dioxus generates:

```
target/ios/
├── MalagaBike.xcodeproj    # Xcode project
├── MalagaBike/             # iOS app bundle
│   ├── Info.plist          # App configuration
│   ├── Assets.xcassets/    # App icons and images
│   └── WebView/            # WKWebView wrapper
└── build/                  # Compiled artifacts
```

## How It Works

The iOS app uses **WKWebView** to run the web application:

1. The Rust/Dioxus code is compiled to WebAssembly (WASM)
2. The iOS app creates a WKWebView instance
3. The WASM app runs inside the webview
4. Web APIs (geolocation, MapLibre, etc.) work through the webview context

This approach provides:
- ✅ Native iOS app packaging
- ✅ App Store distribution capability
- ✅ Native iOS integration (permissions, etc.)
- ✅ Full access to web APIs through WKWebView
- ✅ Same codebase for web and mobile

## Permissions

The app requires location permissions for real-time tracking. These are configured automatically, but you can customize them in `Info.plist`:

- `NSLocationWhenInUseUsageDescription` - Explains why location access is needed

## Troubleshooting

### Build fails with signing error
- Make sure you've set your `development_team` in `Dioxus.toml`
- Ensure you're signed in to Xcode with your Apple ID
- Check that your Apple Developer account is active

### Simulator doesn't launch
- Make sure Xcode Command Line Tools are installed: `xcode-select --install`
- Try resetting the simulator: Device → Erase All Content and Settings

### App crashes on launch
- Check the Xcode console for error messages
- Ensure all assets are properly bundled
- Try rebuilding with `dx clean` first

## Development Workflow

For active development:

```bash
# Start development server with hot reload
dx serve --platform ios

# The app will automatically reload when you save changes to Rust code
```

## Continuous Integration (CI/CD)

The project includes a GitHub Actions workflow that automatically builds the iOS app.

### Automatic Builds

The workflow runs automatically on:
- **Pull Requests** that modify iOS-related files (src/, assets/, configs)
- **Pushes to main branch**

These builds are **unsigned** and used for verification only.

### Manual Builds

You can trigger a manual build with optional code signing:

1. Go to **Actions** tab in GitHub
2. Select **iOS Build** workflow
3. Click **Run workflow**
4. Choose whether to sign the build

### Setting Up Code Signing for CI

To enable signed builds in CI, add these secrets to your repository:

1. Go to **Settings → Secrets and variables → Actions**
2. Add the following secrets:
   - `APPLE_DEVELOPMENT_TEAM` - Your Apple Developer Team ID
   - `CODE_SIGN_IDENTITY` - Your signing identity (e.g., "Apple Development")
   - `IOS_CERTIFICATE_BASE64` - Base64-encoded signing certificate
   - `IOS_CERTIFICATE_PASSWORD` - Certificate password

For detailed instructions on setting up code signing for CI, see the [iOS CI/CD Setup Guide](https://developer.apple.com/documentation/xcode/distributing-your-app-for-beta-testing-and-releases).

### Build Artifacts

After each build, artifacts are available for 14 days:
- Xcode project files
- Build output
- Can be downloaded from the Actions tab

## Distribution

To distribute via TestFlight or App Store:

1. Set up App Store Connect
2. Configure signing in Xcode
3. Archive the app: Product → Archive
4. Upload to App Store Connect
5. Submit for review

## Resources

- [Dioxus Mobile Guide](https://dioxuslabs.com/learn/0.6/guides/mobile)
- [Apple Developer Documentation](https://developer.apple.com/documentation/)
- [WKWebView Documentation](https://developer.apple.com/documentation/webkit/wkwebview)
