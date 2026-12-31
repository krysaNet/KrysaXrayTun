# KrysaXrayTun

**English** | [Русский](README.ru.md)

> **Project Status:** Under active development (setting up the core architecture).

A minimalist cross-platform client for managing network connections and proxy tunnel configurations powered by [Xray-core](https://github.com).

> **Note:** This application is strictly client-side software. It does not provide access to any servers, includes no pre-configured profiles, and requires your own configured node.

## About the Project

Existing client solutions for establishing secure connections (such as when using public Wi-Fi networks or connecting to remote servers) are often either overly bloated or lack feature parity across different platforms.

The goal of this project is to offer a modern, fast, and user-friendly alternative focused on a clean user experience across both desktop operating systems and mobile devices.

### Key Use Cases
* Encrypting and securing traffic on open and public Wi-Fi networks.
* Connecting securely to remote work servers and home infrastructure.
* Managing routing profiles conveniently during the development and testing of network services.

## Architecture

The application architecture is separated into a UI layer and a data-processing layer, ensuring high UI responsiveness and memory safety:

* **User Interface (C++23 / Qt QML):** A declarative, responsive interface built with QML that adapts seamlessly to both desktop OSs and Android. Modern C++23 is used to bind business logic to the UI and interact with platform-specific APIs.
* **Backend & Core Logic (Rust):** Handles parsing of subscription links and individual configurations, data validation, JSON configuration generation, and lifecycle management of the network core. Using Rust minimizes the risk of memory-related bugs and vulnerabilities when processing external data.
* **Network Core (Xray-core):** Handles the underlying traffic tunneling and routing.

## Planned Features

* Support for modern protocols and transports (VLESS, REALITY, XTLS-Vision, Trojan, VMess, etc.).
* Import and automatic parsing of subscription links and standalone configurations.
* Parameter validation and generation of valid JSON configuration files for the core.
* Connection profile management and quick switching between nodes.
* Connection status monitoring and real-time core log viewer.

## Building from Source

This repository hosts the complete source code of the application (C++23, QML, and Rust) for review, auditing, and building from source for your target platform.

### Prerequisites (WIP)
* A C++ compiler with **C++23** standard support
* **Qt 6** (Quick / QML modules)
* **CMake** (version 3.21+)
* **Rust** and **Cargo** (current stable toolchain)
* **Go** (for compiling `Xray-core` if not using a prebuilt binary)

*Detailed build instructions will be added once the base project structure is published.*

## License & Credits

* **KrysaXrayTun** is licensed under the [Mozilla Public License 2.0 (MPL-2.0)](LICENSE).
* **Third-party components:**
    * [XTLS/Xray-core](https://github.com) — core tunneling and routing engine (**MPL-2.0**).
    * [heiher/hev-socks5-tunnel](https://github.com) — TUN-to-SOCKS5 network interface implementation (**MIT**).
    * [Qt Framework](https://qt.io) — cross-platform UI framework (**LGPLv3**).
