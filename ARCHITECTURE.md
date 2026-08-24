# CleanMagic Architecture Overview

## System Design

CleanMagic follows a modular architecture with clear separation of concerns:

```
┌─────────────────────────────────────┐
│        User Interface (UI)           │
│         (eframe + egui)              │
└─────────────────┬───────────────────┘
                  │
┌─────────────────┴───────────────────┐
│      Application Controller          │
│      (Main App Logic & Flow)         │
└─────────────────┬───────────────────┘
                  │
    ┌─────────────┼─────────────┐
    │             │             │
┌───┴────┐  ┌────┴────┐  ┌────┴────┐
│Cleaner │  │ Scanner │  │ Config  │
│Module  │  │ Module  │  │ Module  │
└───┬────┘  └────┬────┘  └────┬────┘
    │            │            │
    └────────────┼────────────┘
                 │
          ┌──────┴──────┐
          │  Utilities  │
          │   (Utils)   │
          └─────────────┘
```

## Module Descriptions

### UI Module (`src/ui/`)

**Responsibility**: All user-facing components and interaction

- `app.rs`: Main application window and state management
- `styles.rs`: Theme and styling configuration
- `components.rs`: Reusable UI widgets

**Key Features**:

- Tab-based navigation (Dashboard, Cleaners, Settings, About)
- Real-time scan progress display
- Statistics and reporting
- User action handling

### Cleaner Module (`src/cleaner/`)

**Responsibility**: File system cleaning operations

- `mod.rs`: Core trait definition and interfaces
- `temp_files.rs`: Temporary file cleanup
- `cache_cleaner.rs`: Application cache cleanup
- `registry_cleaner.rs`: Windows registry cleanup
- `uninstall_remnants.rs`: Leftover file cleanup
- `browser_data.rs`: Browser-specific data cleanup

**Core Trait**:

```rust
pub trait Cleaner {
    fn scan(&self) -> Result<CleanerStats>;
    fn clean(&self) -> Result<CleanerStats>;
    fn get_name(&self) -> String;
}
```

**Design Pattern**: Strategy Pattern
Each cleaner implements the same interface, allowing easy addition of new cleaners.

### Scanner Module (`src/scanner/`)

**Responsibility**: System introspection and file discovery

- Recursive directory scanning
- File metadata collection
- Size calculation

### Config Module (`src/config/`)

**Responsibility**: Configuration management

- Load/save user preferences
- Cleaner selection state
- Theme preferences
- Auto-backup settings

### Utils Module (`src/utils/`)

**Responsibility**: Shared utility functions

- File size formatting
- Path safety validation
- Directory path resolution
- Windows-specific path handling

## Data Flow

### Scanning Process

```
User clicks "Scan"
    ↓
App calls scan_system()
    ↓
For each enabled cleaner:
  - Call cleaner.scan()
  - Collect CleanerStats
  - Update UI with results
    ↓
Display total space to free
```

### Cleaning Process

```
User clicks "Clean"
    ↓
App creates backup (if enabled)
    ↓
For each enabled cleaner:
  - Call cleaner.clean()
  - Collect removal stats
  - Log progress
    ↓
Display cleanup results
Report freed space
```

## Key Data Structures

### CleanerStats

```rust
pub struct CleanerStats {
    pub items_found: u64,      // Items identified for cleaning
    pub space_to_free: u64,    // Total disk space (bytes)
    pub items_removed: u64,    // Items actually removed
    pub space_freed: u64,      // Space actually freed
}
```

### Config

```rust
pub struct Config {
    pub window_width: f32,
    pub window_height: f32,
    pub theme: Theme,
    pub auto_backup: bool,
    pub safe_mode: bool,
    pub selected_cleaners: CleanerConfig,
}
```

## Implementation Details

### Thread Safety

- Uses `Arc<Mutex<>>` for shared mutable state in async contexts
- `tokio` runtime for concurrent operations
- Safe state sharing across UI and worker threads

### Error Handling

- Uses `Result<T, E>` and `anyhow::Result` for error propagation
- Graceful degradation if individual cleaners fail
- User-friendly error messages in UI

### Performance Optimizations

- Multi-threaded directory scanning with `walkdir`
- Async file I/O operations with `tokio`
- Minimal memory allocation during scanning
- Efficient file deletion with proper error recovery

## Extension Points

### Adding a New Cleaner

1. Create module in `src/cleaner/`
2. Implement `Cleaner` trait
3. Register in `ui/app.rs`

### Adding UI Features

1. Create component in `src/ui/components.rs`
2. Integrate into `ui/app.rs`
3. Handle state in `CleanMagicApp`

### Adding Configuration Options

1. Add field to `Config` struct
2. Add UI controls in Settings tab
3. Implement load/save logic

## Security Considerations

### File Access Safety

- Check files before deletion with `is_safe_to_delete()`
- Skip system-critical directories
- Maintain deletion logs

### Registry Access

- Registry operations are read-only by default
- Backup registry before modifications
- Require administrator privileges

### User Consent

- Preview all changes before execution
- Explicit user confirmation for cleanup
- Undo capability through backups

## Future Architecture Improvements

1. **Plugin System**: Allow third-party cleaners
2. **Scheduled Tasks**: Background cleaning jobs
3. **Advanced Analytics**: Detailed reporting
4. **Multi-Threading**: Parallel cleaner execution
5. **Remote Management**: Network administration capabilities
