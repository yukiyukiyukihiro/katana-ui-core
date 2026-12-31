## ADDED Requirements

### Requirement: Final selection follows a document edit

A handled edit that changes the text MUST deliver its final UTF-8 byte range once after the last Change, even when the range has not moved.

#### Scenario: Forward deletion at the caret

- **WHEN** Home collapses the selection in `seed` to byte zero and Delete removes the first character
- **THEN** the controlled root forwards Change with `eed` followed by SelectionChanged with range 0..0
- **AND** retrying a discarded rendering pass does not duplicate the edit

#### Scenario: Replacing selected Unicode text

- **WHEN** typed input or an IME commit replaces selected text ending at the same byte position
- **THEN** the final range follows the replacement text in UTF-8 bytes

#### Scenario: No edit

- **WHEN** Delete is pressed at the end or editing is read-only
- **THEN** neither a change nor an editing selection is emitted

### Requirement: Both document newline keys

A TextArea with submission disabled and EnterOrShiftEnter configured MUST map both Enter and Shift+Enter to newline insertion without altering the default form bindings.

#### Scenario: Retain and synchronize

- **WHEN** either key replaces a full selection before or after controlled synchronization
- **THEN** one newline replaces the selection, followed by the final byte range 1..1 and no Submit

#### Scenario: Other consumers of Enter

- **WHEN** search navigation owns Enter or Shift+Enter
- **THEN** the search moves once in the requested direction without editing the document

#### Scenario: Conflict with form submission

- **WHEN** submission is assigned Enter and newline accepts both keys
- **THEN** validation rejects the conflicting assignment
- **AND** primary-modifier Enter remains available for submission when explicitly configured
