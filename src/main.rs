//! Esqueleto da interface leve para o Galaxy J1 Ace (Android 5.1.1, API 22).
//!
//! Sem terminal e sem ADB no aparelho, então o programa grava o seu log em
//! arquivo. O caminho padrão é o cartão de memória; no computador, cai no
//! diretório temporário quando o caminho não existe.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const LOG_NAME: &str = "j1ace-shell.log";
const SD_LOG_DIR: &str = "/sdcard";

fn log_path() -> PathBuf {
    let sd = PathBuf::from(SD_LOG_DIR);
    if sd.is_dir() {
        sd.join(LOG_NAME)
    } else {
        std::env::temp_dir().join(LOG_NAME)
    }
}

fn log(path: &PathBuf, msg: &str) -> std::io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut f = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(f, "[{stamp}] {msg}")
}

fn main() {
    let path = log_path();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = log(&path, "j1ace-shell iniciado");
    let _ = log(&path, "alvo: armv7 / API 22 (Android 5.1.1)");
    // Próximo passo: abrir a janela (NativeActivity) e desenhar a interface.
    let _ = log(&path, "esqueleto: sem interface ainda");
}
