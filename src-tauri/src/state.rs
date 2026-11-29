use crate::orchestrator::Orchestrator;
use crate::pty::PtyManager;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use sysinfo::System;
use tokio::sync::oneshot;

/// Mensagem enviada entre agentes que ainda aguarda resposta.
pub struct Pending {
    pub from: String,
    pub to: String,
    pub depth: u8,
    pub wait: Option<oneshot::Sender<String>>,
    pub created: Instant,
}

/// Depois disto uma pergunta sem resposta é descartada.
pub const PENDING_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// Remove pendências vencidas. Quem ainda está bloqueado esperando (`wait`) é preservado.
pub fn purge_pending(pending: &mut HashMap<String, Pending>, now: Instant) {
    pending.retain(|_, p| {
        p.wait.as_ref().is_some_and(|w| !w.is_closed())
            || now.saturating_duration_since(p.created) < PENDING_TTL
    });
}

pub struct AppState {
    pub pty: PtyManager,
    pub orch: Mutex<Orchestrator>,
    pub pending: Mutex<HashMap<String, Pending>>,
    pub confirms: Mutex<HashMap<String, oneshot::Sender<bool>>>,
    /// Pedidos do coordenador à interface (recrutar/conectar/dispensar) aguardando resposta.
    pub coords: Mutex<HashMap<String, oneshot::Sender<Result<serde_json::Value, String>>>>,
    /// token -> terminal. Cada terminal recebe o seu próprio segredo (REGENTE_TOKEN); o broker deduz o remetente
    /// do token e ignora qualquer identidade declarada, então um agente não consegue se passar por outro terminal.
    pub term_tokens: Mutex<HashMap<String, String>>,
    pub pipe_name: String,
    pub data_dir: PathBuf,
    pub cli_dir: Option<PathBuf>,
    pub sys: Mutex<System>,
}

/// Endereço do broker: *named pipe* no Windows; socket Unix num diretório **só do usuário** nas demais plataformas.
pub fn default_endpoint() -> String {
    let pid = std::process::id();
    #[cfg(windows)]
    {
        // Sufixo aleatório: outro processo não consegue prever o nome e criar o pipe antes.
        let nonce = uuid::Uuid::new_v4().simple().to_string();
        format!(r"\\.\pipe\regente-broker-{pid}-{}", &nonce[..16])
    }
    #[cfg(unix)]
    {
        let base = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                std::env::temp_dir().join(format!("regente-{}", unsafe { libc::getuid() }))
            });
        base.join("regente")
            .join(format!("broker-{pid}.sock"))
            .display()
            .to_string()
    }
}

impl AppState {
    /// Gera um segredo novo para o terminal (256 bits) e o registra.
    pub fn issue_token(&self, term: &str) -> String {
        let token = format!(
            "{}{}",
            uuid::Uuid::new_v4().simple(),
            uuid::Uuid::new_v4().simple()
        );
        self.term_tokens
            .lock()
            .unwrap()
            .insert(token.clone(), term.to_string());
        token
    }

    /// Invalida todos os segredos do terminal (ao encerrar/matar o processo).
    pub fn revoke_tokens(&self, term: &str) {
        self.term_tokens.lock().unwrap().retain(|_, t| t != term);
    }

    pub fn term_for_token(&self, token: &str) -> Option<String> {
        self.term_tokens.lock().unwrap().get(token).cloned()
    }

    pub fn new(data_dir: PathBuf, cli_dir: Option<PathBuf>) -> Self {
        AppState {
            pty: PtyManager::new(),
            orch: Mutex::new(Orchestrator::new()),
            pending: Mutex::new(HashMap::new()),
            confirms: Mutex::new(HashMap::new()),
            coords: Mutex::new(HashMap::new()),
            term_tokens: Mutex::new(HashMap::new()),
            pipe_name: default_endpoint(),
            data_dir,
            cli_dir,
            sys: Mutex::new(System::new()),
        }
    }
}

#[cfg(test)]
mod pending_tests {
    use super::*;

    fn pending(created: Instant, wait: Option<oneshot::Sender<String>>) -> Pending {
        Pending {
            from: "a".into(),
            to: "b".into(),
            depth: 1,
            wait,
            created,
        }
    }

    #[test]
    fn expired_questions_are_dropped_unless_someone_is_still_waiting() {
        let t0 = Instant::now();
        let later = t0 + PENDING_TTL + Duration::from_secs(1);
        let (tx, _rx) = oneshot::channel();
        let (closed, rx) = oneshot::channel();
        drop(rx);
        let mut m = HashMap::new();
        m.insert("velha".to_string(), pending(t0, None));
        m.insert("desistiu".to_string(), pending(t0, Some(closed)));
        m.insert("esperando".to_string(), pending(t0, Some(tx)));
        m.insert("nova".to_string(), pending(later, None));
        purge_pending(&mut m, later);
        let mut left: Vec<_> = m.keys().map(String::as_str).collect();
        left.sort_unstable();
        assert_eq!(left, ["esperando", "nova"]);
    }

    #[cfg(windows)]
    #[test]
    fn pipe_name_is_not_predictable() {
        assert_ne!(default_endpoint(), default_endpoint());
    }
}
