use model::ShareState;
use tracing::info;

pub struct StateMachine {
    pub current_state: ShareState,
}

impl StateMachine {
    pub fn new() -> Self {
        Self {
            current_state: ShareState::Idle,
        }
    }

    pub fn transition(&mut self, next: ShareState) {
        info!("Transitioning from {:?} to {:?}", self.current_state, next);
        self.current_state = next;
    }
}
