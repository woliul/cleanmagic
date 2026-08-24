# CleanMagic - Professional Windows System Cleaner

A high-performance, industry-standard Windows system and application cleaner built in Rust with a modern GUI interface.

## Features

### System Cleaning

- **Temporary Files Cleaner**: Removes Windows temporary files, cache, and junk
  - Scans `%TEMP%` directories
  - Removes Internet cache files
  - Cleans up crash dumps

- **Application Cache Cleaner**: Removes cached data from applications
  - Browser caches (Chrome, Firefox, Edge)
  - Application installation caches
  - NPM and development tool caches

- **Registry Cleaner**: Identifies and removes invalid registry entries
  - Orphaned application keys
  - Invalid file associations
  - Broken shortcuts

- **Uninstall Remnants Cleaner**: Removes leftover files from uninstalled applications
  - Residual application folders
  - Configuration files
  - Orphaned shortcuts

- **Browser Data Cleaner**: Securely removes browser browsing data
  - Browsing history
  - Cached images and files
  - Cookies and site data

### Safety Features

- **Safe Mode**: Prevents deletion of critical system files
- **Auto Backup**: Creates backups before cleaning operations
- **Dry Run**: Preview what will be cleaned before actually cleaning
- **Undo Capability**: Restore deleted files from backup

### User Interface

- Modern, intuitive dark-themed interface built with egui
- Real-time scanning progress
- Detailed statistics on disk space to be freed
- Easy one-click cleaning operations

## Installation

### Prerequisites

- Windows 10 or later
- Rust 1.70+
- Administrator privileges for running

### Build from Source

```bash
git clone https://github.com/yourusername/cleanmagic.git
cd cleanmagic
cargo build --release
```

The executable will be in `target/release/cleanmagic.exe`

## Usage

### Basic Usage

1. Launch `cleanmagic.exe`
2. Select which cleaners to run
3. Click "Scan System" to preview what will be deleted
4. Review the results
5. Click "Clean Selected" to remove junk files

### Tabs

**Dashboard**:

- View summary of available cleaning operations
- See statistics from recent scans
- Quick access to scan and clean buttons

**Cleaners**:

- Enable/disable specific cleaning modules
- Choose which types of files to clean
- View detailed information about each cleaner

**Settings**:

- Enable/disable Auto Backup
- Toggle Safe Mode
- Configure cleaning preferences
- Adjust theme

**About**:

- Version information
- Contact and support information

## Architecture

### Module Structure

```
src/
├── main.rs              # Application entry point
├── ui/                  # GUI components
│   ├── app.rs          # Main application logic
│   ├── styles.rs       # UI styling
│   └── components.rs   # Reusable UI components
├── cleaner/            # Cleaning implementations
│   ├── temp_files.rs   # Temporary file cleaner
│   ├── cache_cleaner.rs# Application cache cleaner
│   ├── registry_cleaner.rs  # Registry cleaner
│   ├── uninstall_remnants.rs# Uninstall remnants
│   └── browser_data.rs # Browser data cleaner
├── scanner/            # System scanning logic
│   └── mod.rs         # File system scanner
├── config/             # Configuration management
│   └── mod.rs         # Config loading/saving
└── utils/              # Utility functions
    └── mod.rs         # Helper functions
```

### Key Components

#### CleanerStats

Tracks statistics for each cleaning operation:

- `items_found`: Number of items to clean
- `space_to_free`: Total disk space to be freed
- `items_removed`: Number of items actually removed
- `space_freed`: Total space actually freed

#### Cleaner Trait

All cleaners implement this trait:

- `scan()`: Find items to clean
- `clean()`: Remove found items
- `get_name()`: Return cleaner name

## Configuration

Configuration is stored in `%APPDATA%\cleanmagic\config.toml`

```toml
[config]
auto_backup = true
safe_mode = true
theme = "dark"

[selected_cleaners]
clean_temp_files = true
clean_cache = true
clean_registry = true
clean_uninstall_remnants = true
clean_browser_data = false
clean_log_files = false
```

## Performance

CleanMagic is optimized for performance:

- Multi-threaded scanning with tokio async runtime
- Efficient file system traversal with walkdir
- Minimal memory footprint
- Quick scanning of large directories

## Security

- **No network access**: CleanMagic never connects to the internet
- **Open source**: Full source code transparency
- **Safe deletion**: Deleted files can be recovered from backup
- **No data collection**: No telemetry or user tracking
- **Administrator required**: Prevents unauthorized system changes

## Troubleshooting

### "Access Denied" Errors

- Run CleanMagic as Administrator
- Some files may be locked by running processes
- Try running in Safe Mode

### "No items found" During Scan

- Some directories may be empty
- Browser data may be locked if browser is running
- Close applications before cleaning their data

### Unable to Delete Files

- The file may be in use
- Antivirus software may be blocking deletion
- Try restarting after cleaning

## Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Submit a pull request

## License

MIT License - See LICENSE file for details

## Support

For bugs, feature requests, or questions:

- Open an issue on GitHub
- Contact: support@cleanmagic.io

## Disclaimer

CleanMagic is provided as-is. While we take precautions to prevent data loss, deleted files cannot always be recovered. Always maintain regular backups of important data. Use at your own risk.

## Future Roadmap

- [ ] Scheduled cleaning tasks
- [ ] Custom cleaning profiles
- [ ] More advanced registry cleaning
- [ ] Duplicate file finder
- [ ] Large file finder
- [ ] Startup optimization
- [ ] System optimization tools
- [ ] Cloud storage integration
- [ ] Multi-language support
- [ ] Advanced reporting

## Technical Details

### Dependencies

**UI Framework**:

- `egui`: Immediate mode GUI library
- `eframe`: Windowing framework for egui

**System Integration**:

- `windows`: Windows API bindings
- `winreg`: Windows registry access

**Async Runtime**:

- `tokio`: Async runtime for concurrent operations

**File Operations**:

- `walkdir`: Efficient directory traversal
- `tempfile`: Temporary file management

**Data Handling**:

- `serde`: Serialization framework
- `serde_json`: JSON support
- `toml`: TOML configuration format

**Utilities**:

- `humansize`: Human-readable file sizes
- `chrono`: Date/time handling
- `uuid`: Unique identifiers
- `log` / `env_logger`: Logging infrastructure

## Building for Production

```bash
# Release build with optimizations
cargo build --release

# Run tests
cargo test --release

# Check code with clippy
cargo clippy --release

# Format code
cargo fmt
```

---

**CleanMagic** - Keep your Windows system clean, fast, and optimized.
