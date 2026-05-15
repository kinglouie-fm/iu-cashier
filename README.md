# iu-cashier

Desktop cashier and reservation management application built with Vue 3, Tauri, Rust, and SQLite.

## Features

- cashier transaction entry
- reservation management
- daily transaction overview
- PDF export for daily reports and reservation lists
- local SQLite data storage
- manual and automatic local backups

## Requirements

Install the following tools before running the application:

- Node.js
- npm
- Rust and Cargo
- Tauri system dependencies for your operating system

Useful version checks:

```bash
node --version
npm --version
rustc --version
cargo --version
```

For Tauri system setup, follow the official guide for your operating system:

https://tauri.app/start/prerequisites/

## Installation

Clone the repository and install the frontend dependencies:

```bash
git clone <repository-url>
cd iu-cashier/vue-tauri
npm install
```

## Run In Development Mode

Start the desktop application locally:

```bash
npm run tauri dev
```

This starts the Vue development server and opens the Tauri desktop application.

## Build The Application

Create a production build:

```bash
npm run tauri build
```

The generated application bundle is created under:

```text
vue-tauri/src-tauri/target/release/bundle/
```

## Validation Commands

Run the frontend build:

```bash
npm run build
```

Run the Rust backend checks:

```bash
cd src-tauri
cargo check
```

Run the backend test suite:

```bash
cd src-tauri
cargo test
```

If you are already inside `vue-tauri/src-tauri`, run the Cargo commands directly.

## Local Data

The application stores runtime data locally in the operating system's app data directory. This includes:

- `database.sqlite`
- generated PDFs
- local backups
- application settings

The exact directory depends on the operating system and Tauri app configuration.

## Backups

Backups can be created manually from the Settings page.

Automatic backups run only while the application is open. They are scheduled using Luxembourg local time and use the same backup destination configured in Settings.

## Troubleshooting

If Rust build artifacts cause build problems or use too much disk space, clean them:

```bash
cd vue-tauri/src-tauri
cargo clean
```

After cleaning, the next build will take longer because Rust must rebuild dependencies.

## Notes

This project is intended to run locally as a desktop application. It does not require an external server or cloud database.
