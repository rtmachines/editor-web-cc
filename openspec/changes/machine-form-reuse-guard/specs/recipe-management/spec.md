## MODIFIED Requirements

### Requirement: Recipe belongs to one machine
The system SHALL bind each recipe to exactly one machine. A recipe SHALL keep its machine for its whole life (R02, A10, A25).

#### Scenario: Create a recipe on a live machine
- **GIVEN** the live machine `M12` with the unit `U1`
- **WHEN** a ProcessEngineer runs `CreateRecipe` with the machine id of `M12` and the reference number `R-100`
- **THEN** the system creates the recipe `R-100` on `M12`
- **AND** the system creates version 1 as an empty draft
- **AND** the audit log holds the actions `RecipeCreated` and `VersionCreated`

## REMOVED Requirements

### Requirement: Recipe needs a live machine
**Reason**: `CreateRecipe` takes a machine id in place of a machine code (ADR-0239 (i)).
**Migration**: The requirement "Recipe needs a live machine of the sent id" replaces it.

## ADDED Requirements

### Requirement: Recipe needs a live machine of the sent id
The system SHALL create a recipe only on a live machine. `CreateRecipe` SHALL lock the machine of the sent machine id and SHALL require it live under that lock. The system SHALL reject an unknown machine id with `E-PLT-019` and an archived machine with `E-PLT-010` (R02, R29, A14, A32).

#### Scenario: Machine id not found
- **GIVEN** no machine with the id that the request names
- **WHEN** a ProcessEngineer runs `CreateRecipe` with that machine id
- **THEN** the system rejects the command with `E-PLT-019`
- **AND** the system creates no recipe

#### Scenario: Archived machine
- **GIVEN** the archived machine `M3`
- **WHEN** a ProcessEngineer runs `CreateRecipe` with the machine id of `M3`
- **THEN** the system rejects the command with `E-PLT-010` for the code `M3`
- **AND** the system creates no recipe

#### Scenario: Old machine id after a reuse of the code
- **GIVEN** a form of a new recipe that the server rendered before an archive of the machine `M1`
- **AND** a second user archived the old `M1` and created a new `M1`
- **WHEN** a ProcessEngineer sends the form with the machine id of the old `M1`
- **THEN** the system rejects the command with `E-PLT-010` for the code `M1`
- **AND** the new `M1` gets no recipe, and the audit log gets no entry
