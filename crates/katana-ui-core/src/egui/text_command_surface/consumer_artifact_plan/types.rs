use std::path::PathBuf;

pub(super) const SCHEMA_VERSION: u16 = 1;

pub(super) const MULTI_STAGE_SCHEMA_VERSION: u16 = 2;

const MAX_LEAF_IDENTIFIER_LENGTH: usize = 256;

/// KUC-owned generic interaction categories accepted by artifact plans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GenericInteractionClass {
    TextInput,
    ImeCommit,
    Selection,
    Scroll,
    ToolbarActivation,
    FloatingToolbar,
    Search,
    ContextMenu,
    AccessibilityActivation,
    /// Activates the diagnostics scope whose opaque key is the binding's action target.
    DiagnosticsScopeActivation,
    ViewportResize,
    Clipboard,
}

/// Key route for an artifact Search stage after KUC focuses its query input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConsumerArtifactSearchNavigationKey {
    Enter,
    ArrowDown,
    ShiftEnter,
    ArrowUp,
}

/// KUC-owned generic effect categories. They deliberately carry no host semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GenericEffectClass {
    NoHostEffect,
    /// Requires a generic opaque event-transport forwarder, which artifact plans do not expose.
    OpaqueForwarding,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsumerArtifactPlanError {
    UnsupportedSchemaVersion(u16),
    UnsupportedEffectClass(GenericEffectClass),
    EmptyPlan,
    InvalidLeafId,
    DuplicateLeaf(String),
    RevisionOverflow,
    StaleRevision {
        stage: usize,
        expected: u64,
        actual: u64,
    },
    StageAlreadyConsumed(usize),
    IncompleteStageSequence,
    SearchNavigationRequiresSearchStage,
    StageExecutionFailed(usize),
    PlanComplete,
    TokenRootMismatch,
    Root(String),
    ExistingMedia(PathBuf),
    MissingFrame,
    Artifact(String),
    InvalidPng(PathBuf),
    UnicodeEvidence(String),
    ReceiptReuse,
    ReceiptCrossBind,
    UnsupportedClipboardBinding,
    ClipboardPortRequired,
    ClipboardPort(String),
    StaleClipboardResponse,
}

/// Opaque consumer leaf identifier used only to bind a KUC-issued artifact stage.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConsumerArtifactLeafId(String);

impl GenericInteractionClass {
    /// The complete KUC-owned full-editor sequence accepted by v1 artifact plans.
    pub const FULL_EDITOR_SEQUENCE: [Self; 10] = [
        Self::TextInput,
        Self::ImeCommit,
        Self::Selection,
        Self::Scroll,
        Self::ToolbarActivation,
        Self::FloatingToolbar,
        Self::Search,
        Self::ContextMenu,
        Self::AccessibilityActivation,
        Self::ViewportResize,
    ];
}

impl ConsumerArtifactLeafId {
    pub fn new(value: impl Into<String>) -> Result<Self, ConsumerArtifactPlanError> {
        let value = value.into();
        if value.trim().is_empty()
            || value.len() > MAX_LEAF_IDENTIFIER_LENGTH
            || value.contains('\0')
        {
            return Err(ConsumerArtifactPlanError::InvalidLeafId);
        }
        Ok(Self(value))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for ConsumerArtifactLeafId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_tuple("ConsumerArtifactLeafId")
            .field(&self.0)
            .finish()
    }
}
