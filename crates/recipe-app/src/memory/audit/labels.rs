//! Labels of the audit rows from the current rows of the store (ADR-0051 (e)).

use recipe_domain::identity::UserId;
use recipe_domain::machine_link::LoadRequestId;
use recipe_domain::plant::{MachineId, PlcType, PlcTypeId, RecordShape, UnitId};
use recipe_domain::recipe::{ParameterId, RecipeId, RecipeVersionId};

use crate::memory::MemoryState;
use crate::ports::{AggregateId, AuditEntityType, EntityId, EntityLabel};

/// Return the label of the entity `id` of `kind` from its current row.
///
/// `aggregate` is the root of the aggregate of the entry. The connection record has no label of its
/// own, so its label is the code of its machine, which is the aggregate (ADR-0154).
/// A load request gets the code of its machine, the reference of its recipe, and its version number
/// (ADR-0227).
/// A row that no longer exists gives `EntityLabel::Missing`. No label comes from a stored state.
pub(super) fn label(
    state: &MemoryState,
    kind: AuditEntityType,
    id: EntityId,
    aggregate: AggregateId,
) -> EntityLabel {
    let uuid = *id.as_uuid();
    let found = match kind {
        AuditEntityType::Machine => state
            .machines
            .get(&MachineId::from(uuid))
            .map(|row| EntityLabel::Machine(row.code)),
        AuditEntityType::Unit => state
            .units
            .get(&UnitId::from(uuid))
            .map(|row| EntityLabel::Unit(row.path.clone())),
        AuditEntityType::PlcType => state
            .types
            .get(&PlcTypeId::from(uuid))
            .and_then(|row| type_label(&row.plc_type)),
        AuditEntityType::PlcConnection => state
            .machines
            .get(&MachineId::from(*aggregate.as_uuid()))
            .map(|row| EntityLabel::Machine(row.code)),
        AuditEntityType::Recipe => state
            .recipes
            .get(&RecipeId::from(uuid))
            .map(|row| EntityLabel::Recipe(row.reference.clone())),
        AuditEntityType::RecipeVersion => state
            .versions
            .get(&RecipeVersionId::from(uuid))
            .map(|row| EntityLabel::Version(row.number)),
        AuditEntityType::Parameter => parameter_label(state, ParameterId::from(uuid)),
        AuditEntityType::AppUser => state
            .users
            .get(&UserId::from(uuid))
            .map(|row| EntityLabel::User(row.login.clone())),
        AuditEntityType::LoadRequest => load_request_label(state, LoadRequestId::from(uuid)),
        AuditEntityType::AppSetting => None,
    };
    found.unwrap_or(EntityLabel::Missing)
}

/// Return the code of the machine, the reference of the recipe, and the version number of a request.
fn load_request_label(state: &MemoryState, id: LoadRequestId) -> Option<EntityLabel> {
    let request = state.load_requests.get(&id)?;
    let machine = state.machines.get(&request.machine)?;
    let version = state.versions.get(&request.version)?;
    let recipe = state.recipes.get(&version.recipe)?;
    Some(EntityLabel::LoadRequest {
        machine: machine.code,
        reference: recipe.reference.clone(),
        version: version.number,
    })
}

/// Return the tag of the parameter and the number of its version.
fn parameter_label(state: &MemoryState, id: ParameterId) -> Option<EntityLabel> {
    let parameter = state.parameters.get(&id)?;
    let version = state.versions.get(&parameter.version)?;
    Some(EntityLabel::Parameter {
        tag: parameter.tag.clone(),
        version: version.number,
    })
}

/// Return the name and the revision of a struct type. Another type has no name.
fn type_label(plc_type: &PlcType) -> Option<EntityLabel> {
    match plc_type.shape() {
        RecordShape::Struct { name, revision, .. } => Some(EntityLabel::Type {
            name: name.clone(),
            revision: *revision,
        }),
        RecordShape::Primitive { .. } | RecordShape::Array { .. } => None,
    }
}
