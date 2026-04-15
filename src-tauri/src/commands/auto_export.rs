/// Auto Export & System Shutdown commands
/// Uses Python UI automation to export drafts from CapCut/Jianying
use serde::{Deserialize, Serialize};
use std::io::BufRead;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[derive(Deserialize)]
pub struct AutoExportRequest {
    /// Name of the draft to export (must match the name shown in CapCut/Jianying home)
    pub draft_name: String,
    /// Output file path (optional - uses default if empty)
    pub output_path: Option<String>,
    /// "jianying" or "capcut"
    pub app_type: Option<String>,
    /// Resolution: "1080P", "4K", "720P" etc.
    pub resolution: Option<String>,
    /// Framerate: "30fps", "60fps" etc.
    pub framerate: Option<String>,
    /// Timeout in seconds
    pub timeout: Option<u64>,
    /// Shutdown after export completes
    pub shutdown_after: Option<bool>,
    /// Shutdown delay in seconds (default 60)
    pub shutdown_delay: Option<u64>,
}

#[derive(Serialize, Clone)]
pub struct ExportProgress {
    pub status: String,
    pub progress: u32,
    pub message: Option<String>,
    pub output_path: Option<String>,
}

/// Global handle to the export child process for cancellation
static EXPORT_PROCESS: once_cell::sync::Lazy<Mutex<Option<u32>>> =
    once_cell::sync::Lazy::new(|| Mutex::new(None));

/// Find the bundled Python script path
fn find_script() -> Result<String, String> {
    // Check next to the executable first
    if let Ok(exe) = std::env::current_exe() {
        let dir = exe.parent().unwrap_or(std::path::Path::new("."));
        // Development: check src-tauri/scripts/
        let dev_path = dir
            .join("..")
            .join("scripts")
            .join("export_controller.py");
        if dev_path.exists() {
            return Ok(dev_path.to_string_lossy().to_string());
        }
        // Production: check next to exe
        let prod_path = dir.join("scripts").join("export_controller.py");
        if prod_path.exists() {
            return Ok(prod_path.to_string_lossy().to_string());
        }
    }
    // Fallback: relative path
    let fallback = std::path::Path::new("scripts/export_controller.py");
    if fallback.exists() {
        return Ok(fallback.to_string_lossy().to_string());
    }
    Err("export_controller.py not found. Place it in src-tauri/scripts/".to_string())
}

#[tauri::command]
pub async fn auto_export(app: AppHandle, request: AutoExportRequest) -> Result<String, String> {
    let script_path = find_script()?;
    let app_type = request.app_type.as_deref().unwrap_or("jianying");
    let timeout = request.timeout.unwrap_or(1200);

    let mut cmd = Command::new("python");
    cmd.arg(&script_path)
        .arg("--draft")
        .arg(&request.draft_name)
        .arg("--app")
        .arg(app_type)
        .arg("--timeout")
        .arg(timeout.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW

    if let Some(ref output) = request.output_path {
        if !output.is_empty() {
            cmd.arg("--output").arg(output);
        }
    }
    if let Some(ref res) = request.resolution {
        if !res.is_empty() {
            cmd.arg("--resolution").arg(res);
        }
    }
    if let Some(ref fr) = request.framerate {
        if !fr.is_empty() {
            cmd.arg("--framerate").arg(fr);
        }
    }

    let mut child = cmd.spawn().map_err(|e| {
        format!(
            "Failed to start Python. Make sure Python is installed and in PATH. Error: {}",
            e
        )
    })?;

    // Store PID for cancellation
    let pid = child.id();
    if let Ok(mut lock) = EXPORT_PROCESS.lock() {
        *lock = Some(pid);
    }

    // Read stdout in background and emit events
    let stdout = child.stdout.take().ok_or("Failed to capture stdout")?;
    let app_clone = app.clone();
    let shutdown_after = request.shutdown_after.unwrap_or(false);
    let shutdown_delay = request.shutdown_delay.unwrap_or(60);

    let handle = std::thread::spawn(move || {
        let reader = std::io::BufReader::new(stdout);
        let mut last_output_path = String::new();

        for line in reader.lines() {
            if let Ok(line) = line {
                // Try to parse as JSON status
                if let Ok(status) = serde_json::from_str::<serde_json::Value>(&line) {
                    let progress = ExportProgress {
                        status: status["status"].as_str().unwrap_or("unknown").to_string(),
                        progress: status["progress"].as_u64().unwrap_or(0) as u32,
                        message: status["message"].as_str().map(String::from),
                        output_path: status["output_path"].as_str().map(String::from),
                    };

                    if let Some(ref path) = progress.output_path {
                        last_output_path = path.clone();
                    }

                    let _ = app_clone.emit("export-progress", &progress);

                    if progress.status == "error" {
                        return Err(progress
                            .message
                            .unwrap_or_else(|| "Export failed".to_string()));
                    }
                }
            }
        }

        Ok(last_output_path)
    });

    // Wait for process to exit
    let exit_status = child
        .wait()
        .map_err(|e| format!("Process wait error: {}", e))?;

    // Clear stored PID
    if let Ok(mut lock) = EXPORT_PROCESS.lock() {
        *lock = None;
    }

    let result = handle
        .join()
        .map_err(|_| "Thread join error".to_string())?;

    match result {
        Ok(output_path) => {
            if exit_status.success() {
                // Auto shutdown if requested
                if shutdown_after {
                    let _ = app.emit(
                        "export-progress",
                        &ExportProgress {
                            status: "shutting_down".to_string(),
                            progress: 100,
                            message: Some(format!(
                                "System will shutdown in {} seconds",
                                shutdown_delay
                            )),
                            output_path: Some(output_path.clone()),
                        },
                    );
                    let _ = shutdown_system(shutdown_delay);
                }
                Ok(output_path)
            } else {
                Err(format!("Export process exited with code: {:?}", exit_status.code()))
            }
        }
        Err(msg) => Err(msg),
    }
}

#[tauri::command]
pub fn cancel_export() -> Result<String, String> {
    if let Ok(mut lock) = EXPORT_PROCESS.lock() {
        if let Some(pid) = lock.take() {
            // Kill the Python process
            let _ = Command::new("taskkill")
                .args(&["/PID", &pid.to_string(), "/T", "/F"])
                .output();
            return Ok("Export cancelled".to_string());
        }
    }
    Ok("No export running".to_string())
}

#[tauri::command]
pub fn shutdown_system(delay_seconds: u64) -> Result<String, String> {
    Command::new("shutdown")
        .args(&["/s", "/t", &delay_seconds.to_string()])
        .output()
        .map_err(|e| format!("Shutdown command failed: {}", e))?;
    Ok(format!(
        "System will shutdown in {} seconds. Run 'shutdown /a' to cancel.",
        delay_seconds
    ))
}

#[tauri::command]
pub fn cancel_shutdown() -> Result<String, String> {
    Command::new("shutdown")
        .arg("/a")
        .output()
        .map_err(|e| format!("Cancel shutdown failed: {}", e))?;
    Ok("Shutdown cancelled".to_string())
}
