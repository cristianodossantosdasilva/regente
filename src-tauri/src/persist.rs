//! Persistência: escrita atômica, backup rotativo e recuperação após crash.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const MAX_BACKUPS: usize = 10;
/// Intervalo mínimo entre backups (o salvamento é contínuo; evita inundar a pasta).
const BACKUP_INTERVAL: Duration = Duration::from_secs(60);

fn backups_dir(dir: &Path) -> PathBuf {
    dir.join("backups")
}

fn list_backups(dir: &Path) -> Vec<(SystemTime, PathBuf)> {
    let mut v: Vec<(SystemTime, PathBuf)> = fs::read_dir(backups_dir(dir))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            Some((m.modified().ok()?, e.path()))
        })
        .collect();
    v.sort_by(|a, b| b.0.cmp(&a.0)); // mais novo primeiro
    v
}

/// Salva `content` em `dir/workspace.json` de forma atômica, rotacionando backups.
pub fn save_atomic(dir: &Path, content: &str) -> io::Result<()> {
    serde_json::from_str::<serde_json::Value>(content)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("JSON inválido: {e}")))?;
    fs::create_dir_all(dir)?;
    let target = dir.join("workspace.json");
    if target.exists() {
        let recent = list_backups(dir)
            .first()
            .map(|(t, _)| t.elapsed().unwrap_or_default() < BACKUP_INTERVAL)
            .unwrap_or(false);
        if !recent {
            fs::create_dir_all(backups_dir(dir))?;
            let stamp = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            fs::copy(
                &target,
                backups_dir(dir).join(format!("workspace-{stamp}.json")),
            )?;
            for (_, old) in list_backups(dir).into_iter().skip(MAX_BACKUPS) {
                let _ = fs::remove_file(old);
            }
        }
    }
    let tmp = dir.join("workspace.json.tmp");
    {
        use std::io::Write;
        let mut f = fs::File::create(&tmp)?;
        f.write_all(content.as_ref())?;
        f.sync_all()?; // queda de energia não deixa o arquivo vazio depois do rename
    }
    fs::rename(&tmp, &target)
}

/// Grava uma exportação no caminho escolhido pelo usuário; só aceita arquivo `.json` com conteúdo JSON válido.
/// A gravação é atômica: um erro no meio não estraga o arquivo que já existia.
pub fn export_json(path: &Path, content: &str) -> io::Result<()> {
    let invalid = |m: String| io::Error::new(io::ErrorKind::InvalidInput, m);
    let is_json = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"));
    if !path.is_absolute() || !is_json {
        return Err(invalid("o destino deve ser um arquivo .json".into()));
    }
    serde_json::from_str::<serde_json::Value>(content)
        .map_err(|e| invalid(format!("JSON inválido: {e}")))?;
    let name = path
        .file_name()
        .ok_or_else(|| invalid("destino sem nome de arquivo".into()))?
        .to_string_lossy();
    let tmp = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    // create_new: nunca segue nem sobrescreve algo que já exista com o nome temporário.
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    let written = {
        use std::io::Write;
        f.write_all(content.as_bytes()).and_then(|_| f.sync_all())
    };
    drop(f);
    let result = written.and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// Carrega o workspace; se o arquivo principal estiver corrompido, usa o backup válido mais recente.
/// Retorna (conteúdo, recuperado_de_backup).
pub fn load_with_recovery(dir: &Path) -> io::Result<(String, bool)> {
    let valid = |p: &Path| -> Option<String> {
        let s = fs::read_to_string(p).ok()?;
        serde_json::from_str::<serde_json::Value>(&s).ok()?;
        Some(s)
    };
    if let Some(s) = valid(&dir.join("workspace.json")) {
        return Ok((s, false));
    }
    for (_, p) in list_backups(dir) {
        if let Some(s) = valid(&p) {
            return Ok((s, true));
        }
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "workspace não encontrado",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_loads() {
        let d = tempfile::tempdir().unwrap();
        save_atomic(d.path(), r#"{"version":1}"#).unwrap();
        let (s, rec) = load_with_recovery(d.path()).unwrap();
        assert_eq!(s, r#"{"version":1}"#);
        assert!(!rec);
    }

    #[test]
    fn rejects_invalid_json() {
        let d = tempfile::tempdir().unwrap();
        assert!(save_atomic(d.path(), "{oops").is_err());
    }

    #[test]
    fn recovers_from_corrupt_main_file() {
        let d = tempfile::tempdir().unwrap();
        save_atomic(d.path(), r#"{"version":1,"n":1}"#).unwrap();
        // o segundo save cria backup do primeiro
        save_atomic(d.path(), r#"{"version":1,"n":2}"#).unwrap();
        fs::write(d.path().join("workspace.json"), "{corrompido").unwrap();
        let (s, rec) = load_with_recovery(d.path()).unwrap();
        assert!(rec);
        assert!(s.contains("\"n\":1"));
    }

    #[test]
    fn rotates_backups() {
        let d = tempfile::tempdir().unwrap();
        save_atomic(d.path(), r#"{"a":0}"#).unwrap();
        fs::create_dir_all(backups_dir(d.path())).unwrap();
        for i in 0..15 {
            let p = backups_dir(d.path()).join(format!("workspace-{i}.json"));
            fs::write(&p, "{}").unwrap();
            let f = fs::OpenOptions::new().write(true).open(&p).unwrap();
            f.set_modified(SystemTime::now() - Duration::from_secs(3600 + i))
                .unwrap();
        }
        save_atomic(d.path(), r#"{"a":1}"#).unwrap();
        assert!(list_backups(d.path()).len() <= MAX_BACKUPS);
    }
}

#[cfg(test)]
mod export_tests {
    use super::export_json;

    #[test]
    fn exporta_somente_json_valido() {
        let dir = std::env::temp_dir().join(format!("regente-export-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ok = dir.join("ws.regente.json");
        export_json(&ok, r#"{"a":1}"#).unwrap();
        assert_eq!(std::fs::read_to_string(&ok).unwrap(), r#"{"a":1}"#);
        export_json(&ok, r#"{"a":2}"#).unwrap(); // substitui o existente
        assert!(export_json(&ok, "quebrado").is_err());
        assert_eq!(std::fs::read_to_string(&ok).unwrap(), r#"{"a":2}"#);
        assert_eq!(
            std::fs::read_dir(&dir).unwrap().count(),
            1,
            "sobrou temporário"
        );
        assert!(export_json(&dir.join("x.cmd"), "{}").is_err());
        assert!(export_json(&dir.join("y.json"), "nao e json").is_err());
        assert!(export_json(std::path::Path::new("rel.json"), "{}").is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
