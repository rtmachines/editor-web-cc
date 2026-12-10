## ADDED Requirements

### Requirement: Leaf path length in the preview of the parameter form
When the preview of the parameter form adds an array row in memory, it SHALL check the longest leaf path of the tree like `EnsureDerivedType`. A path above `budget.leaf_path_bytes` bytes SHALL give `E-PLT-018` under the field `type` before a save. A preview that adds no array row SHALL run no such check (R13, R39, A26, ADR-0244).

#### Scenario: New array with a long leaf path
- **GIVEN** the draft version 3 of `R-100` on `M9`, and `M9` holds the struct `ST_Deep@1` with a longest leaf path of 125 bytes
- **AND** `M9` has no array type `ARRAY[1000..1001] OF ST_Deep@1`
- **AND** the add form holds no previous preview type
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the add form with that type text
- **THEN** the form shows `E-PLT-018` for the leaf path length under the field `type`
- **AND** the preview shows no leaf rows

#### Scenario: Refused preview keeps the previous grid
- **GIVEN** the add form of the draft version 3 of `R-100` on `M9` with the previous preview type `ARRAY[1..4] OF ST_Motor@1`
- **AND** a sent value text in each leaf row of that grid
- **WHEN** a ProcessEngineer sends the preview `fields=1` with the type text `ARRAY[1000..1001] OF ST_Deep@1`
- **THEN** the form shows `E-PLT-018` under the field `type`
- **AND** the preview shows the leaf rows of `ARRAY[1..4] OF ST_Motor@1`
- **AND** each leaf row keeps its sent value text

#### Scenario: Stored array with a long leaf path
- **GIVEN** the draft version 3 of `R-100` on `M9`, and `M9` holds a stored array type whose longest leaf path has 140 bytes
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the add form with the type text of that stored array
- **THEN** the preview shows the leaf rows of the array and no `E-PLT-018`

#### Scenario: New array with a short leaf path
- **GIVEN** the draft version 3 of `R-100` on `M9`, and `M9` holds the struct `ST_Motor@1` with a longest leaf path of 20 bytes
- **WHEN** a ProcessEngineer sends the preview `fields=1` of the add form with the type text `ARRAY[1..4] OF ST_Motor@1`
- **THEN** the preview shows the leaf rows of the array and no `E-PLT-018`
