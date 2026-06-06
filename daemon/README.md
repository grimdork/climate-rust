# climate-daemon
Simple utilities for long-running processes and graceful shutdowns.

`climate-daemon` provides helpers for programs that need to run in the background or stay active until interrupted. It handles Unix signal notification and privilege dropping.

## Usage

### Graceful shutdown with break_channel

Blocks until the program receives `SIGINT` or `SIGTERM`:

```rust
use climate_daemon;

fn main() {
    println!("Server starting... Press Ctrl+C to stop.");

    // Start listeners, workers, etc.

    climate_daemon::break_channel().recv().unwrap();

    println!("Shutting down gracefully...");
    // Cleanup here
}
```

### Privilege dropping with degrade_to_user

Drop from root to a specified user. Useful for services that bind to privileged ports before switching to a less privileged account:

```rust
match climate_daemon::degrade_to_user("www-data") {
    Ok(()) => println!("Privileges dropped to www-data"),
    Err(e) => eprintln!("Failed to drop privileges: {e}"),
}
```

Returns an error if the process is not running as root or the user lookup fails.

## Notes

- Stdlib only.
- Unix-only (Linux, macOS, BSD).
- Signals handled: `SIGINT` and `SIGTERM`.
- `degrade_to_user` requires root privileges.
