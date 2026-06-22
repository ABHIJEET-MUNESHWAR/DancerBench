//! A registry helper that builds the standard target set.

use dancerbench_core::Target;
use std::sync::Arc;

use crate::targets::SimTarget;

/// Build the default registry: simulated Agave and Firedancer targets.
#[must_use]
pub fn default_targets() -> Vec<Arc<dyn Target>> {
    vec![
        Arc::new(SimTarget::agave()) as Arc<dyn Target>,
        Arc::new(SimTarget::firedancer()) as Arc<dyn Target>,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use dancerbench_types::TargetKind;

    #[test]
    fn builds_two_targets() {
        let t = default_targets();
        assert_eq!(t.len(), 2);
        let kinds: Vec<TargetKind> = t.iter().map(|x| x.kind()).collect();
        assert!(kinds.contains(&TargetKind::Agave));
        assert!(kinds.contains(&TargetKind::Firedancer));
    }
}
