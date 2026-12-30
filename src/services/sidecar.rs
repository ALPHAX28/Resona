use std::{
    collections::HashMap,
    io::{BufReader, BufWriter},
    path::PathBuf,
    process::{Child, ChildStdin, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::models::AppConfig;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Serialize)]
struct RpcRequest<'a> {
    id: u64,
    method: &'a str,
    params: Value,
}

#[derive(Deserialize)]
struct RpcResponse {
    id: Option<u64>,
    ok: bool,
    result: Option<Value>,
    error: Option<String>,
}

/// Manages a persistent background `python -u sidecar/ytm_bridge.py` JSON-RPC daemon.
#[derive(Clone)]
pub struct SidecarClient {
    inner: Arc<SidecarInner>,
}

struct SidecarInner {
    stdin: Mutex<Option<BufWriter<ChildStdin>>>,
    child: Mutex<Option<Child>>,
    pending: Mutex<HashMap<u64, smol::channel::Sender<Result<Value>>>>,
    next_id: AtomicU64,
}

impl SidecarClient {
    pub fn start() -> Self {
        let client = Self {
            inner: Arc::new(SidecarInner {
                stdin: Mutex::new(None),
                child: Mutex::new(None),
                pending: Mutex::new(HashMap::new()),
                next_id: AtomicU64::new(1),
            }),
        };
        if let Err(err) = client.spawn_process() {
            eprintln!("Resona sidecar start warning: {err:#}");
        }
        client
    }

    fn locate_python_and_script() -> (PathBuf, PathBuf, Option<PathBuf>) {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()));
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

        // Prefer the directory alongside the executable first so Start Menu / Desktop
        // launches always resolve the bundled runtime rather than an arbitrary CWD.
        let mut search_roots = Vec::new();
        if let Some(mut dir) = exe_dir {
            search_roots.push(dir.clone());
            for _ in 0..3 {
                if let Some(parent) = dir.parent() {
                    search_roots.push(parent.to_path_buf());
                    dir = parent.to_path_buf();
                }
            }
        }
        search_roots.push(cwd);

        let mut script = PathBuf::from("sidecar/ytm_bridge.py");
        let mut python = PathBuf::from("python");
        let mut portable_home = None;
        for root in &search_roots {
            let candidate_script = root.join("sidecar").join("ytm_bridge.py");
            if candidate_script.exists() {
                script = candidate_script;
                let portable_dir = root.join("python");
                let portable_py = portable_dir.join("python.exe");
                let venv_py = root.join(".venv").join("Scripts").join("python.exe");
                if portable_py.exists() {
                    python = portable_py;
                    portable_home = Some(portable_dir);
                } else if venv_py.exists() {
                    python = venv_py;
                }
                break;
            }
        }
        (python, script, portable_home)
    }

    fn spawn_process(&self) -> Result<()> {
        let (python, script, portable_home) = Self::locate_python_and_script();
        if !script.exists() {
            return Err(anyhow!("Sidecar script not found at {}", script.display()));
        }

        let mut cmd = Command::new(&python);
        cmd.arg("-u")
            .arg(&script)
            .env("RESONA_CONFIG_DIR", AppConfig::dir())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());

        if let Some(home) = portable_home {
            cmd.env("PYTHONHOME", home)
                .env("PYTHONNOUSERSITE", "1")
                .env_remove("PYTHONPATH");
        }

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd
            .spawn()
            .with_context(|| format!("failed to spawn {}", python.display()))?;

        let stdin = child.stdin.take().context("missing child stdin")?;
        let stdout = child.stdout.take().context("missing child stdout")?;

        *self.inner.stdin.lock().unwrap() = Some(BufWriter::new(stdin));
        *self.inner.child.lock().unwrap() = Some(child);

        let inner = self.inner.clone();
        std::thread::Builder::new()
            .name("ytm-sidecar-reader".into())
            .spawn(move || {
                use std::io::BufRead;
                let mut reader = BufReader::new(stdout);
                let mut line = String::new();
                loop {
                    line.clear();
                    match reader.read_line(&mut line) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {
                            let trimmed = line.trim();
                            if trimmed.is_empty() {
                                continue;
                            }
                            if let Ok(resp) = serde_json::from_str::<RpcResponse>(trimmed)
                                && let Some(id) = resp.id
                                && let Some(tx) = inner.pending.lock().unwrap().remove(&id)
                            {
                                let msg = if resp.ok {
                                    Ok(resp.result.unwrap_or(Value::Null))
                                } else {
                                    Err(anyhow!(
                                        resp.error
                                            .unwrap_or_else(|| "Sidecar RPC failed".to_string())
                                    ))
                                };
                                let _ = tx.send_blocking(msg);
                            }
                        }
                    }
                }
                let mut pending = inner.pending.lock().unwrap();
                for (_, tx) in pending.drain() {
                    let _ = tx.send_blocking(Err(anyhow!("ytmusicapi sidecar disconnected")));
                }
                *inner.stdin.lock().unwrap() = None;
            })?;

        Ok(())
    }

    pub async fn call<T: DeserializeOwned + Send + 'static>(
        &self,
        method: &'static str,
        params: Value,
    ) -> Result<T> {
        let client = self.clone();
        let val = client.call_raw(method, params).await?;
        Ok(serde_json::from_value(val)?)
    }

    pub async fn call_raw(&self, method: &'static str, params: Value) -> Result<Value> {
        let id = self.inner.next_id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = smol::channel::bounded(1);
        self.inner.pending.lock().unwrap().insert(id, tx);

        let payload = serde_json::to_string(&RpcRequest { id, method, params })?;
        let inner = self.inner.clone();
        let self_for_spawn = self.clone();

        let write_res = smol::unblock(move || -> Result<()> {
            use std::io::Write;
            let mut guard = inner.stdin.lock().unwrap();
            if guard.is_none() {
                drop(guard);
                self_for_spawn.spawn_process()?;
                guard = inner.stdin.lock().unwrap();
            }
            let writer = guard.as_mut().context("sidecar stdin unavailable")?;
            writer.write_all(payload.as_bytes())?;
            writer.write_all(b"\n")?;
            writer.flush()?;
            Ok(())
        })
        .await;

        if let Err(err) = write_res {
            self.inner.pending.lock().unwrap().remove(&id);
            return Err(err);
        }

        rx.recv().await.context("sidecar response channel closed")?
    }
}

impl Drop for SidecarInner {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.lock().unwrap().take() {
            let _ = child.kill();
        }
    }
}
