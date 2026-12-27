use super::root::KucRootEventBatchContext;
use crate::egui::accesskit_frame::AccessKitEvidence;

#[derive(Debug, Clone)]
pub(crate) struct BoundAccessKitEvidence {
    root_identity: String,
    state_revision: u64,
    correlation_fingerprint: String,
    entries: Vec<AccessKitEvidence>,
}

impl BoundAccessKitEvidence {
    pub(crate) fn matching_entries(
        &self,
        context: &KucRootEventBatchContext,
        root_identity: &str,
    ) -> &[AccessKitEvidence] {
        if self.matches(context, root_identity) {
            self.entries.as_slice()
        } else {
            &[]
        }
    }

    pub(crate) fn matches(&self, context: &KucRootEventBatchContext, root_identity: &str) -> bool {
        self.root_identity == root_identity
            && self.state_revision == context.state_revision()
            && self.correlation_fingerprint == context.correlation_fingerprint()
    }
}

impl BoundAccessKitEvidence {
    pub(super) fn bind_frame(
        entries: Vec<AccessKitEvidence>,
        root_identity: &str,
        context: &KucRootEventBatchContext,
    ) -> Self {
        Self {
            root_identity: root_identity.to_owned(),
            state_revision: context.state_revision(),
            correlation_fingerprint: context.correlation_fingerprint().to_owned(),
            entries,
        }
    }
}
