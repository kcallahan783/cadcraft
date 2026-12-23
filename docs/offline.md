# Local desktop deployment

This fork ships a desktop app and CLI without an update service, TCP control server or MCP bridge. The desktop app uses local file plotters only. Use a PDF export when you need a printable file. It does not automatically load acad.lsp or acaddoc.lsp from the support folder. Explicitly opened scripts still run.

Resetting preferences, importing an upstream profile, starting the launcher or changing an environment variable cannot enable those integrations in these binaries. The desktop refuses a configured control port. The CLI refuses all MCP modes before connecting or serving requests. Clear CADCRAFT_CONTROL_PORT in existing launch shortcuts. The UI keeps the legacy checkUpdatesAtStart field false and rejects attempts to enable it.

## Build from a locked snapshot

Use an approved Rust toolchain, linker and OS SDK. The project requires Rust 1.95 or later. Pin exact versions in the build image. The local vendor directory is excluded from Git. This repository defaults Cargo to offline mode, so a fresh checkout without dependencies fails until staged.

On a connected staging machine, from the repository root, prepare a fresh directory for the exact checked-out lockfile. Skip this step if you already have a verified matching archive.

```sh
CARGO_NET_OFFLINE=false cargo vendor --locked --versioned-dirs offline-vendor > vendor-generated.toml
diff -u .cargo/vendor.toml vendor-generated.toml
tar -czf offline-vendor.tar.gz offline-vendor
sha256sum Cargo.lock offline-vendor.tar.gz > build-inputs.sha256
```

Review any source mapping differences before continuing. Transfer the source, vendor archive and independently authenticated checksums to a clean disconnected builder. Run these commands at the root of that checkout.

```sh
sha256sum -c build-inputs.sha256
tar -xzf offline-vendor.tar.gz
cargo --config .cargo/vendor.toml metadata --frozen --format-version 1 > /dev/null
cargo --config .cargo/vendor.toml build --frozen --release -p cadcraft -p cadcraft-cli
sha256sum target/release/cadcraft target/release/cadcraft-cli
```

On Windows use the corresponding .exe paths. Deploy the reviewed binaries directly. Do not substitute the upstream releases linked in the inherited documentation. Recheck the lockfile, vendor mapping and binary hashes for each update. Cargo's network setting applies to dependency resolution. Keep build scripts, compiler plugins and packaging tools inside the network boundary too.

For Linux AppImage packaging supply local APPIMAGETOOL and APPIMAGE_RUNTIME_FILE paths. Both Flatpak manifests omit network and host updater permissions. Azure signing requires a staged AZURE_SIGNING_DLIB path. Cloud signing, timestamping, Flatpak repository setup and upstream release workflows can contact external services. Keep those out of the disconnected build.

## Enforce isolation

Use a dedicated account or VM without network access, shared drives, clipboard synchronization, cloud storage or launcher integration. Restrict the profile, logs, autosaves and input/output folders to local storage. Keep executables and shared libraries read-only. A filesystem path can still point at a network mount, and a separate program can relay local data. The web build and its embedding API are outside this desktop policy.

Before admitting sensitive documents, monitor the deployed app and child processes with synthetic files through launch, idle, open, save, export and restart. Verify that MCP and control requests fail, no listener appears and no external traffic succeeds. Review any attempted network access. Preserve the OS restrictions after testing.
