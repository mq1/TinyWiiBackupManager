

### `TinyWiiBackupManager`:star: A tiny game backup and homebrew app manager for the Wii

[![release: vX.X.X](https://img.shields.io/github/v/release/mq1/TinyWiiBackupManager)](https://github.com/mq1/TinyWiiBackupManager/releases/latest) [![license: GPL-3.0](https://img.shields.io/github/license/mq1/TinyWiiBackupManager)](https://github.com/mq1/TinyWiiBackupManager/blob/main/COPYING)


TinyWiiBackupManager is intended strictly for legal homebrew use and is not affiliated with or endorsed by Nintendo. Use of TinyWiiBackupManager for pirated or unauthorized copies of games is strictly prohibited.

![](assets/screenshot.png "App Screenshot")

## :sparkles: Features

- **Lightweight & fast**: Native app written in Rust and Iced, no Electron!

- **Vast platform support**:

  - :window: Windows 7+ | x86 (32-bit), x64 (64-bit), arm64 (Qualcomm Snapdragon etc.)

  - :apple: macOS 10.12+ | x86\_64 (Intel), arm64 (Apple Silicon/M1+)

  - :penguin: Linux ~2014+ | x86 (32-bit), x86\_64 (64-bit), arm64 (Raspberry PIs etc.)

#### :video\_game: Game Management

- **Games view**: Manage your Wii and GameCube games

- **Format Support**: .iso, .rvz and major formats thanks to [NOD](https://github.com/encounter/nod)

- **Automatic Splitting**: .wbfs file splitting when needed

- **Partition Stripping**: Remove the update partition to save space

- **Game Archiving**: Archive games using RVZ+zstd-19

- **Integrity Checks**: Verify game files for corruption

- **GameTDB**: Fetch covers and `wiitdb.xml` from GameTDB

- **TxtCodes**: Download cheat codes from geckocodes.org (web archive), codes.rc24.xyz and gamehacking.org

#### :toolbox: Wii Homebrew Management

- **Apps view**: Manage Wii homebrew applications

- **OSC view**: Download apps from the Open Shop Channel

- **Wiiload**: Send apps directly to Wii via network


## :arrow\_down: Downloads


| **:window: Windows** |
| - |
| :arrow\_right: [Download standalone binary](https://github.com/mq1/TinyWiiBackupManager/releases/latest)   
  
:package: `winget install -e --id mq1.TinyWiiBackupManager`  |


| **:apple: macOS** |
| - |
| :arrow\_right: [Download universal DMG](https://github.com/mq1/TinyWiiBackupManager/releases/latest)  |


| **:penguin: Linux** |
| - |
| :arrow\_right: [Download on Flathub](https://flathub.org/apps/it.mq1.TinyWiiBackupManager) (recommended for most users)   
:arrow\_right: [Download AppImage](https://github.com/mq1/TinyWiiBackupManager/releases/latest)  |


## :page\_facing\_up: Additional Info

For useful tips, check out the [Wiki](https://github.com/mq1/TinyWiiBackupManager/wiki)


## :robot: AI disclaimer

Generative AI was used in some isolated development tasks such as:

- Troubleshooting (for ex. "why is this github workflow failing?")

- Language learning (for ex. "is there a more idiomatic way of writing this snippet?", "Explain X")

- Isolated snipped generation (for ex. [https://github.com/mq1/TinyWiiBackupManager/blob/main/crates/gui/src/util/split\_file\_reader.rs\#L68-L93](https://github.com/mq1/TinyWiiBackupManager/blob/main/crates/gui/src/util/split_file_reader.rs#L68-L93))

- Advice and research (for ex. "how do i do X in Y library/API", "how does this protocol work?")

- Limited use of IDE tab completion.

I used the following AI services (in order of most to least used): Google Gemini (web), Windsurf (IDE tab completion), Anthropic Claude (web), Microsoft Copilot (web)

**Almost all of the actual code is hand written**


Made with :white\_heart::pink\_heart::light\_blue\_heart::brown\_heart::black\_heart::heart::orange\_heart::yellow\_heart::green\_heart::blue\_heart::purple\_heart: for the Wii homebrew community 

