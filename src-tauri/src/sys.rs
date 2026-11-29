//! Utilidades de sistema: uso de CPU/RAM por árvore de processos, git, busca no PATH, base64.
use std::collections::HashMap;
use std::process::Command;
use sysinfo::{Pid, ProcessStatus, ProcessesToUpdate, System};

#[cfg(windows)]
fn hidden(cmd: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000) // CREATE_NO_WINDOW
}
#[cfg(not(windows))]
fn hidden(cmd: &mut Command) -> &mut Command {
    cmd
}

/// CPU (% de um núcleo normalizado pelo total de núcleos) e RAM (bytes) somados na árvore de cada raiz.
pub fn tree_usage(sys: &mut System, roots: &[(String, u32)]) -> HashMap<String, (f32, u64)> {
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1) as f32;
    let mut children: HashMap<Pid, Vec<Pid>> = HashMap::new();
    // No Linux o sysinfo lista cada thread como um "processo" que repete a RAM do dono: ignore-as.
    for (pid, p) in sys.processes() {
        if p.thread_kind().is_some() {
            continue;
        }
        if let Some(parent) = p.parent() {
            children.entry(parent).or_default().push(*pid);
        }
    }
    let mut out = HashMap::new();
    for (id, root) in roots {
        let mut stack = vec![Pid::from_u32(*root)];
        let (mut cpu, mut mem) = (0f32, 0u64);
        let mut seen = 0;
        while let Some(pid) = stack.pop() {
            seen += 1;
            if seen > 512 {
                break;
            }
            if let Some(p) = sys.process(pid) {
                cpu += p.cpu_usage();
                mem += p.memory();
            }
            if let Some(c) = children.get(&pid) {
                stack.extend(c.iter().copied());
            }
        }
        out.insert(id.clone(), (cpu / cores, mem));
    }
    out
}

/// Há algum processo filho vivo (nem thread, nem zumbi) de `pid`?
pub fn has_live_child(pid: u32) -> bool {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let parent = Some(Pid::from_u32(pid));
    sys.processes().values().any(|p| {
        p.thread_kind().is_none() && p.status() != ProcessStatus::Zombie && p.parent() == parent
    })
}

pub fn which(name: &str) -> Option<String> {
    let finder = if cfg!(windows) { "where.exe" } else { "which" };
    let o = hidden(&mut Command::new(finder)).arg(name).output().ok()?;
    if !o.status.success() {
        return None;
    }
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .next()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn default_shell() -> String {
    if cfg!(windows) {
        if which("pwsh.exe").is_some() {
            "pwsh.exe".into()
        } else {
            "powershell.exe".into()
        }
    } else {
        unix_shell(std::env::var("SHELL").ok())
    }
}

/// Shell padrão no Unix: o `$SHELL` do usuário se for um caminho absoluto; senão `/bin/sh`.
/// Nunca procura executáveis do Windows (`pwsh.exe`), que o WSL expõe no PATH por interoperabilidade.
pub fn unix_shell(env_shell: Option<String>) -> String {
    match env_shell {
        Some(sh) if sh.starts_with('/') && !sh.trim().is_empty() => sh,
        _ => "/bin/sh".into(),
    }
}

/// No Linux/WSL, converte `D:\\pasta` (workspace vindo do Windows) em `/mnt/d/pasta`.
pub fn windows_to_wsl_path(path: &str) -> Option<String> {
    let b = path.as_bytes();
    if b.len() < 3 || !b[0].is_ascii_alphabetic() || b[1] != b':' || !matches!(b[2], b'\\' | b'/') {
        return None;
    }
    Some(format!(
        "/mnt/{}/{}",
        (b[0] as char).to_ascii_lowercase(),
        path[3..].replace('\\', "/")
    ))
}

/// Caminho utilizável nesta plataforma: fora do Windows, converte caminhos `D:\...` para `/mnt/d/...`.
pub fn resolve_path(path: &str) -> String {
    if cfg!(windows) {
        return path.to_string();
    }
    windows_to_wsl_path(path).unwrap_or_else(|| path.to_string())
}

/// Aceita só caminhos relativos simples: sem raiz, prefixo de unidade, `.` ou `..`.
pub fn is_plain_relative(rel: &std::path::Path) -> bool {
    rel.components().next().is_some()
        && rel
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
}

/// Destino de um arquivo de contexto em `<root>/.regente/<rel>`. Recusa se algum trecho abaixo de
/// `root` já for link simbólico ou junção, que levaria a escrita para fora do workspace.
pub fn context_target(
    root: &std::path::Path,
    rel: &std::path::Path,
) -> Result<std::path::PathBuf, String> {
    if !is_plain_relative(rel) {
        return Err("caminho inválido".into());
    }
    let mut target = root.to_path_buf();
    for part in std::path::Path::new(".regente").join(rel).components() {
        target.push(part);
        if std::fs::symlink_metadata(&target).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err("caminho inválido: há um link no destino".into());
        }
    }
    Ok(target)
}

pub fn git(cwd: &str, args: &[&str]) -> Result<String, String> {
    let o = hidden(&mut Command::new("git"))
        .arg("-C")
        .arg(resolve_path(cwd))
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if o.status.success() {
        Ok(String::from_utf8_lossy(&o.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&o.stderr).trim().to_string())
    }
}

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if c.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_shell_uses_env_shell_or_falls_back() {
        assert_eq!(unix_shell(Some("/bin/zsh".into())), "/bin/zsh");
        assert_eq!(
            unix_shell(Some("pwsh.exe".into())),
            "/bin/sh",
            "nunca um executável do Windows"
        );
        assert_eq!(unix_shell(Some("".into())), "/bin/sh");
        assert_eq!(unix_shell(None), "/bin/sh");
    }

    #[test]
    fn windows_paths_map_to_wsl_mounts() {
        assert_eq!(
            windows_to_wsl_path("D:\\Projetos\\Ativos").as_deref(),
            Some("/mnt/d/Projetos/Ativos")
        );
        assert_eq!(windows_to_wsl_path("/home/x"), None);
        assert_eq!(windows_to_wsl_path("C:"), None);
    }

    #[test]
    fn context_target_refuses_links_that_leave_the_workspace() {
        use std::path::Path;
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let rel = Path::new("notes/a.md");
        assert!(context_target(root.path(), rel).is_ok());
        let link = root.path().join(".regente");
        #[cfg(unix)]
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();
        #[cfg(windows)]
        assert!(Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(outside.path())
            .output()
            .unwrap()
            .status
            .success());
        assert!(context_target(root.path(), rel).is_err());
    }

    #[test]
    fn context_paths_cannot_escape() {
        use std::path::Path;
        assert!(is_plain_relative(Path::new("notas/a.md")));
        for bad in ["", "../a", "/etc/passwd", "a/../../b", "./a"] {
            assert!(!is_plain_relative(Path::new(bad)), "{bad}");
        }
        #[cfg(windows)]
        for bad in ["\\Users\\x", "C:x", "C:\\x"] {
            assert!(!is_plain_relative(Path::new(bad)), "{bad}");
        }
    }

    #[test]
    fn base64_matches_known_vectors() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn tree_usage_sees_current_process() {
        let mut s = System::new();
        let me = std::process::id();
        let u = tree_usage(&mut s, &[("self".into(), me)]);
        assert!(u["self"].1 > 0);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn tree_usage_does_not_count_threads_as_processes() {
        use std::sync::{Arc, Barrier};
        const THREADS: usize = 8;
        let barrier = Arc::new(Barrier::new(THREADS + 1));
        let handles: Vec<_> = (0..THREADS)
            .map(|_| {
                let b = barrier.clone();
                std::thread::spawn(move || {
                    b.wait();
                    b.wait();
                })
            })
            .collect();
        barrier.wait(); // todas as threads estão vivas

        let mut s = System::new();
        let me = std::process::id();
        let total = tree_usage(&mut s, &[("self".into(), me)])["self"].1;
        let own = s.process(Pid::from_u32(me)).unwrap().memory();

        barrier.wait();
        for h in handles {
            h.join().unwrap();
        }
        // Os testes rodam em série e não deixam filhos grandes; contando threads daria ~9x.
        assert!(total < own * 2, "total={total} processo={own}");
    }
}
