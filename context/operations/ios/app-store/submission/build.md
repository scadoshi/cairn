# Build the iOS app (release)

Produce a signed `Cairn.ipa` ready to upload, the recurring runbook for every version. Cairn's version of zwipe's `build.md`, with the parts a local-only app never needs cut out. To upload and submit what this produces, continue to [publish.md](publish.md). One-time setup (Apple Developer account, the App ID for `com.scadoshi.count`, an Apple Distribution certificate, an App Store provisioning profile saved as `~/certs/Count_App_Store.mobileprovision`) is the same as zwipe's `context/operations/ios/setup.md`; do that once and don't repeat it here.

Entitlements are checked in: `Entitlements.plist` for debug and `Entitlements-Release.plist` for the store, identical except `get-task-allow`. The team prefix is zwipe's.

## Always the latest Xcode

Apple's submission allowlist rejects binaries linked against anything but the current Xcode and SDK, with a misleading "beta Xcode" message. Before a release build, update Xcode from the App Store, check `xcodebuild -version`, then wipe the cached iOS objects so cargo relinks:

```bash
rm -rf target/aarch64-apple-ios target/dx/cairn/release/ios
```

The plist keys in `Dioxus.toml` are re-patched below anyway.

## 1. Build

```bash
dx build --release --platform ios --device true
APP=target/dx/cairn/release/ios/Cairn.app
```

## 2. Patch Info.plist

Dioxus writes these from a stale template.

```bash
# iPhone only: Apple wants exactly one platform and cairn has no iPad layout.
/usr/libexec/PlistBuddy \
  -c "Delete :CFBundleSupportedPlatforms" \
  -c "Add :CFBundleSupportedPlatforms array" \
  -c "Add :CFBundleSupportedPlatforms:0 string iPhoneOS" \
  -c "Delete :UIDeviceFamily" \
  -c "Add :UIDeviceFamily array" \
  -c "Add :UIDeviceFamily:0 integer 1" \
  $APP/Info.plist

# Marketing version = Cargo.toml's; build number increments every upload and
# is never reused. Record both in history.md. Build 1 was 1.0.0.
/usr/libexec/PlistBuddy \
  -c "Set :CFBundleShortVersionString <VERSION>" \
  -c "Set :CFBundleVersion <BUILD>" \
  $APP/Info.plist

# SDK and Xcode keys from the live toolchain.
XCODE_BUILD=$(xcodebuild -version | awk '/Build version/ {print $3}')
XCODE_VERSION=$(xcodebuild -version | awk 'NR==1 {gsub(/\./,"",$2); printf "%s0", $2}')
SDK_VERSION=$(xcrun --sdk iphoneos --show-sdk-version)
SDK_BUILD=$(xcrun --sdk iphoneos --show-sdk-build-version)
OS_BUILD=$(sw_vers -buildVersion)
for kv in \
  "DTXcode:string:$XCODE_VERSION" \
  "DTXcodeBuild:string:$XCODE_BUILD" \
  "DTSDKName:string:iphoneos$SDK_VERSION" \
  "DTSDKBuild:string:$SDK_BUILD" \
  "DTPlatformName:string:iphoneos" \
  "DTPlatformVersion:string:$SDK_VERSION" \
  "DTPlatformBuild:string:$SDK_BUILD" \
  "BuildMachineOSBuild:string:$OS_BUILD"; do
  KEY="${kv%%:*}"; REST="${kv#*:}"; TYPE="${REST%%:*}"; VAL="${REST#*:}"
  /usr/libexec/PlistBuddy -c "Delete :$KEY" $APP/Info.plist 2>/dev/null
  /usr/libexec/PlistBuddy -c "Add :$KEY $TYPE $VAL" $APP/Info.plist
done
```

## 3. Compile the icon catalog

dx never runs `actool`, so without this the bundle has no `Assets.car` and Apple rejects the upload with "Missing required icon file ... 120x120". `scripts/icon.py` writes every size this needs into `assets/favicon/`, and the catalog build is a script so the device route and this one stay identical:

```bash
scripts/ios/icons.sh $APP
```

It compiles the catalog, adds the `CFBundleIcons` keys, and fails loudly if no `Assets.car` came out. Safe to run twice on the same bundle.

If `actool` can't produce `Assets.car`, the iOS platform isn't installed: `xcodebuild -downloadPlatform iOS`.

## 4. Sign

```bash
security find-identity -v -p codesigning     # the "Apple Distribution" entry
cp ~/certs/Count_App_Store.mobileprovision $APP/embedded.mobileprovision
codesign --force --sign "<HASH-OR-NAME>" --entitlements Entitlements-Release.plist $APP
```

If `codesign` fails with `errSecInternalComponent` (dx's own signing step fails the same way), the shell is in an ssh security session, not the GUI login: there the login keychain counts as locked and can't prompt, and `security show-keychain-info ~/Library/Keychains/login.keychain-db` says "User interaction is not allowed". An agent pane hits this when its herdr server was started over ssh (`launchctl managername` prints `Background`, and the server's environment carries `SSH_CONNECTION`). No password is needed: restart the herdr server from a GUI terminal, or run the sign and package steps as a one-shot job in the GUI domain, where the keychain is already unlocked:

```bash
# sign.plist: Label, ProgramArguments (/bin/bash and a script holding steps 4 and 5),
# StandardOutPath and StandardErrorPath to a log, RunAtLoad true
launchctl bootstrap gui/$(id -u) sign.plist   # runs the script once, in the GUI session
cat sign.log
launchctl bootout gui/$(id -u)/<Label>        # unload it; nothing persists
```

## 5. Package

```bash
rm -f Cairn.ipa && mkdir -p Payload && cp -r $APP Payload/ && zip -r Cairn.ipa Payload && rm -rf Payload
```

**Next:** `open -a Transporter ~/Developer/cairn/Cairn.ipa` opens it ready to Deliver; the rest is [publish.md](publish.md).
