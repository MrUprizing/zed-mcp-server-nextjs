use zed_extension_api as zed;
use std::path::PathBuf;

struct NextjsDevtoolsMcpExtension;

impl zed::Extension for NextjsDevtoolsMcpExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _context_server_id: &zed::ContextServerId,
        _project: &zed::Project,
    ) -> zed::Result<zed::Command> {
        // Try to get the system's node binary path. If that fails, return the error.
        let node_path = zed::node_binary_path()?;

        // Build an OS-aware path to npx located beside the node binary. If we can't find a
        // suitable candidate, fall back to a plain `npx` (or `npx.cmd` on Windows) so the
        // executable can be resolved via PATH.
        let npx_path = {
            let node_pb = PathBuf::from(&node_path);
            if let Some(dir) = node_pb.parent() {
                let mut candidates: Vec<PathBuf> = Vec::new();
                if cfg!(windows) {
                    candidates.push(dir.join("npx.cmd"));
                    candidates.push(dir.join("npx.exe"));
                    // Some environments may have `npx` without an extension
                    candidates.push(dir.join("npx"));
                } else {
                    candidates.push(dir.join("npx"));
                }

                // Pick the first candidate that exists on disk.
                if let Some(found) = candidates.into_iter().find(|p| p.exists()) {
                    found.to_string_lossy().into_owned()
                } else {
                    // Fallback to PATH resolution.
                    if cfg!(windows) { "npx.cmd".to_string() } else { "npx".to_string() }
                }
            } else {
                // If we can't determine the parent directory of the node binary, fall back to PATH.
                if cfg!(windows) { "npx.cmd".to_string() } else { "npx".to_string() }
            }
        };

        Ok(zed::Command {
            command: npx_path,
            args: vec!["-y".to_string(), "next-devtools-mcp@latest".to_string()],
            env: std::env::vars().collect(),
        })
    }
}

zed::register_extension!(NextjsDevtoolsMcpExtension);
