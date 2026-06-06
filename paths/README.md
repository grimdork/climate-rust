# climate-paths
Cross-platform directory resolution for configuration and data.

`climate-paths` ensures your application stores its data in the correct place depending on the operating system, following platform-specific conventions.

## Usage

```rust
use climate_paths;

let dir = climate_paths::Paths::new("myapp").unwrap();
println!("User config: {}", dir.user_base.display());
println!("Server config: {}", dir.server_base.display());
```

Default paths by platform:

| OS | User config | Server config |
| :--- | :--- | :--- |
| macOS | `~/Library/Application Support/myapp` | `~/Library/Application Support/myapp` |
| Linux/Unix | `$XDG_CONFIG_HOME/myapp` or `~/.config/myapp` | `/etc/myapp` |
| Windows | `{FOLDERID_RoamingAppData}\myapp` | `{FOLDERID_ProgramData}\myapp` |

### File and directory checks

```rust
if climate_paths::dir_exists("/etc/myapp") { /* ... */ }
if climate_paths::file_exists("/etc/myapp/config.ini") { /* ... */ }
```

## Notes

- Stdlib only.
- Uses `os`, `env`, and platform-specific APIs.
