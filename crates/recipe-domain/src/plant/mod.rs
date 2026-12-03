//! The Plant Model context of `domain-model.md` section 2.1.
//!
//! This module holds the value objects and the error type of machines,
//! units, and PLC types.

mod array_dimension;
mod connection;
mod data_block_number;
mod error;
mod errors;
mod ids;
mod iec_literal;
mod iec_names;
mod leaf_path;
mod lexical;
pub mod limits;
mod live_units;
mod machine;
mod machine_code;
mod platform;
mod plc_type;
mod primitive;
mod s7_address;
mod s7_layout;
mod s7_width;
mod siemens_names;
mod string_encoding;
mod string_length;
mod type_expr;
mod type_name;
mod type_tree;
mod type_trees;
mod unit_path;
mod unit_usage;

pub use array_dimension::{ArrayDimension, ArrayDimensionReason, ArrayDimensions};
pub use connection::{
    AmsNetId, AmsNetIdReason, CommMode, ConnectionFields, ConnectionPlan, ConnectionTarget,
    ConnectionTextReason, HostReason, ModeReason, PasswordPlan, PasswordState, PlcAddress,
    PlcConnection, PlcHost, PlcLogin, PlcPassword, Rack, RangeReason, RestUrlReason, Slot,
    StoredPassword, TcpPort,
};
pub use data_block_number::{DataBlockNumber, check_data_block};
pub use error::{DerivedTypeReason, PlantError, TypeLimit};
pub use errors::PlantErrors;
pub use ids::{MachineId, PlcConnectionId, PlcTypeId, UnitId};
pub use iec_literal::{IecLiteral, IecLiteralReason, RuleSet, TimeType};
pub use iec_names::{
    IEC_EXTRA_KEYWORDS, IEC_RESERVED_STRUCT_NAMES, check_codesys_members, check_iec_names,
    is_iec_reserved_member_name, is_iec_reserved_struct_name,
};
pub(crate) use leaf_path::extended;
pub use leaf_path::{LeafPath, LeafPathReason, LeafSegment, LeafTarget};
pub use live_units::{LiveUnit, LiveUnits};
pub use machine::{Machine, StoredMachine, StoredUnit, Unit};
pub use machine_code::{MachineCode, MachineCodeReason};
pub use platform::{PlcPlatform, PlcPlatformReason};
pub use plc_type::{PlcType, PlcTypeRecord, RecordShape, TypeKind, TypeMember};
pub use primitive::{LeafClass, LeafClassReason, Primitive, PrimitiveReason};
pub use s7_address::{S7Address, S7AddressReason, S7Width};
pub use s7_layout::{S7Layout, S7Member, S7Start, s7_members};
pub use siemens_names::{
    SIEMENS_RESERVED_NAMES, check_siemens_struct_name, is_siemens_reserved_name,
};
pub use string_encoding::{StringEncoding, StringEncodingReason, check_string_encoding};
pub use string_length::{StringKind, StringLength, StringLengthReason};
pub use type_expr::{BaseExpr, TypeExpr};
pub use type_name::{
    MemberName, MemberNameReason, RESERVED_KEYWORDS, TypeName, TypeNameReason, is_reserved_name,
};
#[cfg(test)]
pub(crate) use type_tree::fixtures;
pub(crate) use type_tree::index_tuples;
#[cfg(test)]
pub(crate) use type_tree::strategy;
pub use type_tree::{Leaf, PlatformTypes, TypeNode, TypeTree};
pub use type_trees::{Outdated, TypeTrees};
pub use unit_path::UnitPath;
pub use unit_usage::UnitUsage;
