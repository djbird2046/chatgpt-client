# ChatGPT Client

[简体中文](README-zh_CN.md) · [Download ChatGPT Client](https://github.com/djbird2046/chatgpt-client/releases/latest)

> Related project · [DeepSeek Client](https://github.com/djbird2046/deepseek-client) · [Download DeepSeek Client](https://github.com/djbird2046/deepseek-client/releases/latest)

Since `ChatGPT Classic` has officially announced that it will be discontinued on January 30, 2027, but because the author personally prefers to use Chat and Codex as two separate apps, a wrapper client has been specifically packaged. It is a pure wrapper that does not save user information and can be used safely.
Special thanks to [Vitul](https://github.com/agentos-org/vitul) for this packaging—it is simple and easy to use, and highly recommended.

**An unofficial macOS app for `chatgpt.com`, built as a personal learning project.** It is independently maintained and has no affiliation with or endorsement from OpenAI. It opens the live ChatGPT website in a native macOS window using Vitul and WebKit. No API key is required.

![ChatGPT home page in a native macOS window](docs/screenshots/chat.png)

## What the app adds

- A draggable native title bar that follows the website's appearance and dims behind web dialogs.
- A Page menu for Home (`⌘⇧H`), Back (`⌘[`), Forward (`⌘]`), and Reload (`⌘R`). On sign-in pages outside the main ChatGPT interface, the top-right ellipsis opens the same commands. Both menus follow the macOS app language in English, Simplified Chinese, or Traditional Chinese.
- A loading indicator for page navigation. External links open in your default browser, while supported sign-in redirects can continue in the app.

## Screenshots

| Images | Shopping |
| --- | --- |
| [![Images page](docs/screenshots/images.png)](docs/screenshots/images.png) | [![Shopping page](docs/screenshots/shopping.png)](docs/screenshots/shopping.png) |
| **Plugins** | **Settings** |
| [![Plugins page](docs/screenshots/plugins.png)](docs/screenshots/plugins.png) | [![Settings page](docs/screenshots/settings.png)](docs/screenshots/settings.png) |

## Install on Apple Silicon

Download the `.dmg` from the latest release, open it, and drag the `.app` to `Applications`. [Latest release](https://github.com/djbird2046/chatgpt-client/releases/latest)

## Build from source

Install Node.js with npm, the Rust toolchain, and Apple's Xcode Command Line Tools. From the repository root, run:

```sh
npm ci
npm run build
open "src-vitul/target/release/bundle/macos/ChatGPT Client.app"
```

The app built from source uses the bundle identifier `net.djbird.chatgptclient`.

The build has been verified on Apple Silicon with macOS 27.2.1. Intel Macs and older macOS versions have yet to be verified. The build uses ad hoc signing for local use.

## Sign-in and microphone access

Sign-in happens on the live ChatGPT website and its supported identity providers. The app uses its own WebKit session. Dictation and voice can request macOS microphone access when you start them. Availability of web features and sign-in methods depends on the live website.

### Fill a saved username or password

On the ChatGPT, Google, or Apple sign-in page, right-click the email, username, or password field and choose **AutoFill → Passwords…**. Select the matching account in the macOS picker. For sign-in forms that ask for the username and password on separate screens, use the same menu in each field as needed.

On macOS Sequoia and later, with the field focused, you can use the system contextual menu shortcut (`Control` + `Return` by default) to open the menu from the keyboard. [Apple's contextual menu shortcut](https://developer.apple.com/videos/play/wwdc2024/10124/?time=524)

### Google passkey sign-in

Google's passkey prompt does not open in the current app. ChatGPT Client displays the Google sign-in page in `WKWebView`. Apple requires the app and the sign-in domain to authorize an association on both sides before a web view can use that domain's passkeys. This build has no such association with Google's sign-in domain. [Apple passkey requirements for web views](https://developer.apple.com/documentation/authenticationservices/supporting-passkeys) · [Apple associated domains](https://developer.apple.com/documentation/xcode/supporting-associated-domains)

To continue signing in inside ChatGPT Client, select **Try another way** on Google's passkey screen. Choose a method Google offers for your account, such as a password or a Google prompt on your phone. For passkey sign-in, open `chatgpt.com` in Safari or Chrome. The browser and ChatGPT Client keep separate sign-in sessions. [Google passkey help](https://support.google.com/accounts/answer/13548313?hl=en)

When reporting an issue, include your macOS version, Mac architecture, and steps to reproduce it. Remove account details and private chat content from screenshots and logs.

## License and branding

The project source is released under the [MIT License](LICENSE). Third-party dependencies retain their respective licenses. The ChatGPT name and logo belong to OpenAI. Use of those marks is subject to the [OpenAI Brand Guidelines](https://openai.com/brand/).

When using or distributing this project or a derivative, please avoid impersonating OpenAI, implying official authorization or endorsement, or using its name to mislead or defraud others. Users and distributors are responsible for their own conduct.
