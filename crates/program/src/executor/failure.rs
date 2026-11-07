//! Typed surface failures survive formatting and never authorize action retries.
use super::*;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum DispatchPhase {
    #[default]
    BeforeDispatch,
    Dispatched,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FailureClass {
    Lookup,
    Action,
    Surface,
    Budget,
    Contract,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeFailure {
    pub class: FailureClass,
    pub phase: DispatchPhase,
    pub message: String,
}
impl Executor {
    pub(super) fn failed_surface(&mut self, error: SurfaceError) -> String {
        let class = match &error {
            SurfaceError::Lookup(_) => FailureClass::Lookup,
            SurfaceError::Action(_) => FailureClass::Action,
            SurfaceError::Other(_) => FailureClass::Surface,
        };
        let message = surface_error(error);
        // A peer error can contain a large payload. Reserve before retaining or
        // copying it into Monty exceptions and SDK event diagnostics.
        if let Err(message) = self.host_budget.charge(message.len().saturating_mul(8)) {
            self.failure = Some(RuntimeFailure {
                class: FailureClass::Budget,
                phase: self.dispatch_phase,
                message: message.clone(),
            });
            return message;
        }
        self.failure = Some(RuntimeFailure {
            class,
            phase: self.dispatch_phase,
            message: message.clone(),
        });
        message
    }
    pub(super) fn dispatched(&mut self) {
        self.dispatch_phase = DispatchPhase::Dispatched;
        self.writes.attempted = true;
    }
}
