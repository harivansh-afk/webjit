//! Only a positively identified detachment before dispatch permits target recovery.
use super::*;
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum PreparationError {
    #[error("target detached before dispatch; resolve its role/name again")]
    Detached,
    #[error(transparent)]
    Failed(#[from] SurfaceError),
}
pub type PrepareTarget = Arc<
    dyn Fn(
            u64,
            bool,
        ) -> std::pin::Pin<Box<dyn Future<Output = Result<(), PreparationError>> + Send>>
        + Send
        + Sync,
>;

impl Executor {
    pub fn with_prepare_target(mut self, prepare: PrepareTarget) -> Self {
        self.prepare_target = Some(prepare);
        self
    }
    pub(super) async fn prepare_dispatch(
        &mut self,
        stmt: &Stmt,
        prepared: &mut action_targets::PreparedAction,
    ) -> Result<(), String> {
        self.dispatch_phase = DispatchPhase::BeforeDispatch;
        if !matches!(
            stmt,
            Stmt::Click { .. } | Stmt::Fill { .. } | Stmt::Select { .. }
        ) {
            return Ok(());
        }
        let Some(prepare) = self.prepare_target.clone() else {
            if let (Some(reveal), Some(id)) = (
                self.reveal_target.clone(),
                prepared
                    .native_click
                    .as_ref()
                    .map(|(id, _)| *id)
                    .or(prepared.reference),
            ) {
                self.env(reveal(id)).await?;
            }
            return Ok(());
        };
        let deadline = Instant::now() + webjit_cdp::budget::HOST_CALL;
        loop {
            let Some(id) = prepared
                .native_click
                .as_ref()
                .map(|(id, _)| *id)
                .or(prepared.reference)
            else {
                return Ok(());
            };
            match prepare(id, matches!(stmt, Stmt::Fill { .. })).await {
                Ok(()) => return Ok(()),
                Err(PreparationError::Failed(error)) => return Err(self.failed_surface(error)),
                Err(PreparationError::Detached) => {
                    let (role, name) = prepared.identity.as_ref().filter(|(_, name)| !name.is_empty()).ok_or_else(|| self.failed_surface(SurfaceError::Lookup("detached unnamed target cannot be recovered; inspect the page and select a named control".into())))?;
                    let tree = self.env(self.surface.clone().fresh_tree()).await?;
                    self.host_budget.tree(&tree)?;
                    let candidates: Vec<_> = tree
                        .root
                        .walk()
                        .filter(|node| {
                            webjit_core::compatible_role(role, &node.role)
                                && normalize(name) == normalize(&node.name)
                        })
                        .collect();
                    let replacement = match candidates.as_slice() {
                        [node] => Some(node.r#ref),
                        [] => None,
                        _ => {
                            let closest = candidates
                                .iter()
                                .take(3)
                                .map(|node| {
                                    format!(
                                        "{} {} (e{})",
                                        node.role,
                                        webjit_core::quote(
                                            &node.name.chars().take(90).collect::<String>()
                                        ),
                                        node.r#ref
                                    )
                                })
                                .collect::<Vec<_>>()
                                .join(", ");
                            return Err(self.failed_surface(SurfaceError::Lookup(format!("ambiguous replacement for detached target; select a distinct ref before retrying; closest: {closest}"))));
                        }
                    };
                    self.tree = Some(tree);
                    if let Some(reference) = replacement {
                        let mut recovered = stmt.clone();
                        match &mut recovered {
                            Stmt::Click { target }
                            | Stmt::Fill { target, .. }
                            | Stmt::Select { target, .. } => {
                                *target = Target {
                                    r#ref: Some(reference),
                                    ..Default::default()
                                }
                            }
                            _ => return Err("detached target is not a recoverable action".into()),
                        }
                        let (_, mut actions) = self.prepare_actions(&[recovered]).await?;
                        *prepared = actions.remove(0);
                        prepared.repaired = true;
                    }
                    if Instant::now() >= deadline {
                        return Err(self.failed_surface(SurfaceError::Lookup("target kept detaching before dispatch; wait for the page to settle and inspect it".into())));
                    }
                    if replacement.is_none() {
                        self.env(
                            self.surface.clone().wait_for_change(
                                deadline
                                    .saturating_duration_since(Instant::now())
                                    .min(Duration::from_millis(100)),
                            ),
                        )
                        .await?;
                    }
                }
            }
        }
    }
}
