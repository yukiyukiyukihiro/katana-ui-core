use super::super::{
    ConsumerArtifactPlanError, ConsumerArtifactStageBinding, GenericEffectClass,
    GenericInteractionClass,
};
use std::collections::BTreeSet;

pub(super) fn validate_bindings(
    bindings: &[ConsumerArtifactStageBinding],
) -> Result<(), ConsumerArtifactPlanError> {
    if bindings.is_empty() {
        return Err(ConsumerArtifactPlanError::EmptyPlan);
    }
    let mut leaves = BTreeSet::new();
    for binding in bindings {
        if binding.effect != GenericEffectClass::NoHostEffect {
            return Err(ConsumerArtifactPlanError::UnsupportedEffectClass(
                binding.effect,
            ));
        }
        if !leaves.insert(binding.leaf.clone()) {
            return Err(ConsumerArtifactPlanError::DuplicateLeaf(
                binding.leaf.as_str().to_owned(),
            ));
        }
        if binding.search_navigation_key.is_some()
            && binding.interaction != GenericInteractionClass::Search
        {
            return Err(ConsumerArtifactPlanError::SearchNavigationRequiresSearchStage);
        }
        if (binding.interaction == GenericInteractionClass::Clipboard)
            != binding.clipboard_operation.is_some()
        {
            return Err(ConsumerArtifactPlanError::UnsupportedClipboardBinding);
        }
    }
    Ok(())
}

pub(super) fn validate_sequence(
    bindings: &[ConsumerArtifactStageBinding],
    requires_full_editor_sequence: bool,
) -> Result<(), ConsumerArtifactPlanError> {
    let matches_full_sequence = bindings.len()
        == GenericInteractionClass::FULL_EDITOR_SEQUENCE.len()
        && bindings
            .iter()
            .zip(GenericInteractionClass::FULL_EDITOR_SEQUENCE)
            .all(|(binding, expected)| binding.interaction == expected);
    if requires_full_editor_sequence && !matches_full_sequence {
        return Err(ConsumerArtifactPlanError::IncompleteStageSequence);
    }
    Ok(())
}

pub(super) fn validate_revisions(
    bindings: &[ConsumerArtifactStageBinding],
    initial_revision: u64,
) -> Result<(), ConsumerArtifactPlanError> {
    for (index, binding) in bindings.iter().enumerate() {
        let expected = initial_revision
            .checked_add(index as u64)
            .ok_or(ConsumerArtifactPlanError::RevisionOverflow)?;
        let actual = binding
            .token()
            .ok_or(ConsumerArtifactPlanError::StageAlreadyConsumed(index))?
            .revision();
        if actual != expected {
            return Err(ConsumerArtifactPlanError::StaleRevision {
                stage: index,
                expected,
                actual,
            });
        }
    }
    Ok(())
}
