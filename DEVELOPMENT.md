# DEVELOPMENT GUIDE

## Setup Development Environment

### Prerequisites

- Rust 1.70+ ([Install from rustup.rs](https://rustup.rs/))
- Windows 10 or later
- Visual Studio Build Tools (for compilation)

### Clone and Setup

```bash
git clone https://github.com/yourusername/cleanmagic.git
cd cleanmagic
cargo build
```

## Project Structure

```
cleanmagic/
├── src/
│   ├── main.rs              # Application entry point
│   ├── ui/                  # User interface module
│   │   ├── app.rs          # Main app window and logic
│   │   ├── styles.rs       # UI styling and themes
│   │   └── components.rs   # Reusable UI components
│   ├── cleaner/            # Cleaning operations
│   │   ├── mod.rs          # Cleaner trait definition
│   │   ├── temp_files.rs   # Temp file cleaner
│   │   ├── cache_cleaner.rs# Cache cleaner
│   │   ├── registry_cleaner.rs  # Registry cleaner
│   │   ├── uninstall_remnants.rs# Uninstall remnants
│   │   └── browser_data.rs # Browser data cleaner
│   ├── scanner/            # System scanning
│   │   └── mod.rs          # File system scanning
│   ├── config/             # Configuration
│   │   └── mod.rs          # Config management
│   └── utils/              # Utilities
│       └── mod.rs          # Helper functions
├── Cargo.toml              # Project manifest
├── README.md               # Main documentation
├── DEVELOPMENT.md          # This file
└── .gitignore             # Git ignore file
```

## Development Workflow

### Running the Application

```bash
# Development build (faster compilation)
cargo run

# Release build (optimized)
cargo build --release
./target/release/cleanmagic.exe
```

### Testing

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_function_name
```

### Code Quality

```bash
# Format code
cargo fmt

# Check code with Clippy
cargo clippy --all-targets --all-features

# Run security audit
cargo audit
```

### Building Release

```bash
# Build optimized release binary
cargo build --release

# Binary location
./target/release/cleanmagic.exe
```

## Adding New Features

### Adding a New Cleaner

1. Create a new file in `src/cleaner/`:

```rust
// src/cleaner/my_cleaner.rs
use crate::cleaner::{Cleaner, CleanerStats};
use anyhow::Result;

pub struct MyCleanerName;

impl MyCleanerName {
    pub fn new() -> Self {
        Self
    }
}

impl Cleaner for MyCleanerName {
    fn scan(&self) -> Result<CleanerStats> {
        // Implement scanning logic
        Ok(CleanerStats {
            items_found: 0,
            space_to_free: 0,
            items_removed: 0,
            space_freed: 0,
        })
    }

    fn clean(&self) -> Result<CleanerStats> {
        // Implement cleaning logic
        Ok(CleanerStats {
            items_found: 0,
            space_to_free: 0,
            items_removed: 0,
            space_freed: 0,
        })
    }

    fn get_name(&self) -> String {
        "My Cleaner Name".to_string()
    }
}
```

2. Add module to `src/cleaner/mod.rs`:

```rust
pub mod my_cleaner;
```

3. Register in UI (`src/ui/app.rs`):

```rust
use crate::cleaner::my_cleaner::MyCleanerName;

// Add to cleaners vector in scan_system() and clean_system()
```

### Adding UI Components

1. Create component in `src/ui/components.rs`:

```rust
pub struct MyComponent {
    // Fields
}

impl MyComponent {
    pub fn new() -> Self {
        Self { /* ... */ }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        // Render UI
    }
}
```

2. Use in app (`src/ui/app.rs`):

```rust
use crate::ui::components::MyComponent;

pub struct CleanMagicApp {
    my_component: MyComponent,
    // ...
}
```

## Debugging

### Enable Debug Logging

```bash
RUST_LOG=debug cargo run
```

### Set Debug Level in Code

```rust
use log::{debug, info, warn, error};

info!("This is an info message");
debug!("This is a debug message");
warn!("This is a warning");
error!("This is an error");
```

### Run with Console Output

```bash
cargo run -- 2>&1 | more
```

## Performance Tips

- Use `cargo build --release` for production builds
- Profile code with `cargo flamegraph`
- Use `walkdir` for directory traversal (already implemented)
- Leverage async operations with `tokio` for I/O

## Common Issues

### Compilation Fails

```bash
# Clear build cache and rebuild
cargo clean
cargo build
```

### Registry Access Denied

- Run as Administrator
- Some registry keys require elevated privileges

### File Deletion Issues

- Files may be locked by running processes
- Close applications before cleaning their data
- Check permissions

## Code Style Guidelines

- Follow Rust naming conventions (snake_case for functions/variables)
- Use descriptive variable names
- Add comments for complex logic
- Use `?` operator for error propagation
- Keep functions focused and single-purpose
- Document public APIs with doc comments

## Building Documentation

```bash
# Generate and open documentation
cargo doc --open
```

## CI/CD

GitHub Actions can be configured in `.github/workflows/` for:

- Automated testing
- Code quality checks
- Release builds

## Contributing

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Commit changes: `git commit -am 'Add my feature'`
4. Push to branch: `git push origin feature/my-feature`
5. Submit a Pull Request

## Support

For development questions:

- Check existing issues
- Create detailed bug reports
- Include system information and logs
