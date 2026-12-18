# ChatGPT Client

[English](README.md) · [下载 ChatGPT Client](https://github.com/djbird2046/chatgpt-client/releases/latest)

> 关联项目 · [DeepSeek Client](https://github.com/djbird2046/deepseek-client) · [下载 DeepSeek Client](https://github.com/djbird2046/deepseek-client/releases/latest)

由于 `ChatGPT Classic` 官方宣布于2027年1月30日不再使用，但由于作者个人习惯于Chat和Codex分开2个App使用，所以特意封装了一个套壳客户端，纯套壳不保存用户信息，可安全使用。
特别感谢 [Vitul](https://github.com/agentos-org/vitul) 用于本次封装，简单易用，强烈推荐。

**一个用于打开 `chatgpt.com` 的非官方 macOS 应用，也是个人练习项目。** 本项目由个人独立维护，与 OpenAI 无隶属关系，也未获其背书。应用通过 Vitul 和 WebKit 在 macOS 原生窗口中加载 ChatGPT 网页，无需 API Key。

![在 macOS 原生窗口中打开 ChatGPT 主页](docs/screenshots/chat.png)

## 应用提供的功能

- 可拖动的原生顶栏，随网页主题变色，并在网页弹窗打开时一起变暗。
- 「页面」菜单提供主页（`⌘⇧H`）、上一页（`⌘[`）、下一页（`⌘]`）和刷新（`⌘R`）。离开 ChatGPT 主界面进入登录页时，点击右上角的三个点可使用同一组命令。两处菜单跟随 macOS 的应用语言，支持简体中文、繁体中文和英文。
- 页面导航时显示加载提示。外站链接交给默认浏览器打开，支持的登录跳转可以继续在应用内完成。

## 应用截图

| 图像 | 购物 |
| --- | --- |
| [![图像页面](docs/screenshots/images.png)](docs/screenshots/images.png) | [![购物页面](docs/screenshots/shopping.png)](docs/screenshots/shopping.png) |
| **插件** | **设置** |
| [![插件页面](docs/screenshots/plugins.png)](docs/screenshots/plugins.png) | [![设置页面](docs/screenshots/settings.png)](docs/screenshots/settings.png) |

## 在 Apple Silicon Mac 上安装

从最新版本下载并打开 `.dmg`，将其中的 `.app` 拖到「应用程序」。 [最新版本](https://github.com/djbird2046/chatgpt-client/releases/latest)

## 从源码构建

安装带 npm 的 Node.js、Rust 工具链和 Apple 的 Xcode Command Line Tools。在仓库根目录运行：

```sh
npm ci
npm run build
open "src-vitul/target/release/bundle/macos/ChatGPT Client.app"
```

从源码构建的应用使用 Bundle ID `net.djbird.chatgptclient`。

已在 Apple Silicon 和 macOS 27.2.1 上验证构建。Intel Mac 和更早的 macOS 版本尚未验证。构建产物使用适合本地运行的 ad hoc 签名。

## 登录和麦克风权限

登录由 ChatGPT 网页及其支持的身份验证服务处理，应用使用独立的 WebKit 会话。启动听写或语音对话时，应用可能会请求 macOS 麦克风权限。网页功能和登录方式以网站实际提供的为准。

### 填写已保存的账号或密码

在 ChatGPT、Google 或 Apple 的登录页，右键点击邮箱、账号或密码输入框，选择 **自动填充 → 密码…**，再从 macOS 的选择器中选取对应账号。如果账号和密码分两步输入，可以在相应的输入框里分别使用这个菜单。

在 macOS Sequoia 及更新版本中，也可以先选中输入框，再按系统的快捷菜单键（默认 `Control` + `Return`）打开同一菜单。 [Apple 快捷菜单键说明](https://developer.apple.com/videos/play/wwdc2024/10124/?time=524)

### Google 通行密钥登录

当前版本无法在应用内唤起 Google 通行密钥验证。ChatGPT Client 通过 `WKWebView` 显示 Google 登录页。Apple 要求应用和登录域名双方配置关联，内嵌网页才能使用该域名的通行密钥。当前构建与 Google 登录域名没有建立这项关联。 [Apple 内嵌网页通行密钥要求](https://developer.apple.com/documentation/authenticationservices/supporting-passkeys) · [Apple 关联域名说明](https://developer.apple.com/documentation/xcode/supporting-associated-domains)

要继续在 ChatGPT Client 内登录，请在 Google 的通行密钥页面点击 **Try another way（尝试其他方式）**，选择 Google 为该账号提供的验证方式，例如密码或手机上的 Google 提示。如果需要使用通行密钥，可在 Safari 或 Chrome 中直接打开 `chatgpt.com`。浏览器和 ChatGPT Client 各自保存登录状态。 [Google 通行密钥帮助](https://support.google.com/accounts/answer/13548313?hl=zh-Hans)

反馈问题时，请附上 macOS 版本、Mac 芯片架构和复现步骤，并移除截图或日志里的账号信息和私人聊天内容。

## 许可证和品牌

本项目源码以 [MIT 许可证](LICENSE) 发布。第三方依赖遵循各自的许可证。ChatGPT 名称和标识归 OpenAI 所有，使用这些标识须遵循 [OpenAI 品牌指南](https://openai.com/brand/)。

使用或分发本项目及其衍生版本时，请勿冒充 OpenAI、暗示获得官方授权或背书，或借其名义误导、欺骗他人。使用者和分发者应对自己的行为负责。
