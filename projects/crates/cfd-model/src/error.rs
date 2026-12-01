use std::fmt;

use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

/// Stable, machine-readable error kind.
///
/// Every variant maps to exactly one code string via [`Self::code`]. The codes
/// are part of the public contract used by the CLI, the Node-API addon and the
/// TypeScript SDK, so they must not change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CfdErrorKind {
    /// `boundary/invalid`.
    BoundaryInvalid,
    /// `buoyancy/invalid`.
    BuoyancyInvalid,
    /// `capability/not-implemented`.
    CapabilityNotImplemented,
    /// `checkpoint/invalid`.
    CheckpointInvalid,
    /// `checkpoint/io`.
    CheckpointIo,
    /// `checkpoint/mismatch`.
    CheckpointMismatch,
    /// `cli/invalid-boundary-kind`.
    CliInvalidBoundaryKind,
    /// `cli/invalid-convection-scheme`.
    CliInvalidConvectionScheme,
    /// `cli/invalid-inlet-profile`.
    CliInvalidInletProfile,
    /// `cli/invalid-line`.
    CliInvalidLine,
    /// `cli/invalid-number`.
    CliInvalidNumber,
    /// `cli/invalid-obstacle-kind`.
    CliInvalidObstacleKind,
    /// `cli/invalid-seed`.
    CliInvalidSeed,
    /// `cli/invalid-side`.
    CliInvalidSide,
    /// `cli/invalid-time-scheme`.
    CliInvalidTimeScheme,
    /// `cli/invalid-time-series`.
    CliInvalidTimeSeries,
    /// `cli/invalid-turbulence-model`.
    CliInvalidTurbulenceModel,
    /// `cli/invalid-units`.
    CliInvalidUnits,
    /// `cli/missing-argument`.
    CliMissingArgument,
    /// `cli/missing-option`.
    CliMissingOption,
    /// `cli/missing-value`.
    CliMissingValue,
    /// `cli/unknown-command`.
    CliUnknownCommand,
    /// `cli/unknown-format`.
    CliUnknownFormat,
    /// `cli/unknown-option`.
    CliUnknownOption,
    /// `document/format`.
    DocumentFormat,
    /// `document/no-path`.
    DocumentNoPath,
    /// `document/parse`.
    DocumentParse,
    /// `document/serialize`.
    DocumentSerialize,
    /// `document/version`.
    DocumentVersion,
    /// `export/invalid-field`.
    ExportInvalidField,
    /// `export/invalid-layout`.
    ExportInvalidLayout,
    /// `export/invalid-line`.
    ExportInvalidLine,
    /// `export/invalid-samples`.
    ExportInvalidSamples,
    /// `export/mesh`.
    ExportMesh,
    /// `export/needs-line`.
    ExportNeedsLine,
    /// `export/no-field`.
    ExportNoField,
    /// `file/exists`.
    FileExists,
    /// `fluid/invalid`.
    FluidInvalid,
    /// `fluid/invalid-viscosity`.
    FluidInvalidViscosity,
    /// `fluid/invalid-viscosity-model`.
    FluidInvalidViscosityModel,
    /// `initial/invalid`.
    InitialInvalid,
    /// `io/read`.
    IoRead,
    /// `io/write`.
    IoWrite,
    /// `mesh/invalid`.
    MeshInvalid,
    /// `obstacle/invalid`.
    ObstacleInvalid,
    /// `obstacle/not-found`.
    ObstacleNotFound,
    /// `particle/invalid`.
    ParticleInvalid,
    /// `porous/invalid`.
    PorousInvalid,
    /// `porous/not-found`.
    PorousNotFound,
    /// `pressure/invalid`.
    PressureInvalid,
    /// `probe/invalid`.
    ProbeInvalid,
    /// `probe/not-found`.
    ProbeNotFound,
    /// `reference/invalid`.
    ReferenceInvalid,
    /// `scalar/invalid`.
    ScalarInvalid,
    /// `solver/invalid`.
    SolverInvalid,
    /// `solver/non-finite`.
    SolverNonFinite,
    /// `solver/unstable`.
    SolverUnstable,
    /// `thermal/invalid`.
    ThermalInvalid,
    /// `time/invalid`.
    TimeInvalid,
    /// `transient/invalid`.
    TransientInvalid,
    /// `turbulence/invalid`.
    TurbulenceInvalid,
    /// `wallFunction/invalid`.
    WallFunctionInvalid,
}

impl CfdErrorKind {
    /// Every variant in declaration order.
    const ALL: &'static [Self] = &[
        Self::BoundaryInvalid,
        Self::BuoyancyInvalid,
        Self::CapabilityNotImplemented,
        Self::CheckpointInvalid,
        Self::CheckpointIo,
        Self::CheckpointMismatch,
        Self::CliInvalidBoundaryKind,
        Self::CliInvalidConvectionScheme,
        Self::CliInvalidInletProfile,
        Self::CliInvalidLine,
        Self::CliInvalidNumber,
        Self::CliInvalidObstacleKind,
        Self::CliInvalidSeed,
        Self::CliInvalidSide,
        Self::CliInvalidTimeScheme,
        Self::CliInvalidTimeSeries,
        Self::CliInvalidTurbulenceModel,
        Self::CliInvalidUnits,
        Self::CliMissingArgument,
        Self::CliMissingOption,
        Self::CliMissingValue,
        Self::CliUnknownCommand,
        Self::CliUnknownFormat,
        Self::CliUnknownOption,
        Self::DocumentFormat,
        Self::DocumentNoPath,
        Self::DocumentParse,
        Self::DocumentSerialize,
        Self::DocumentVersion,
        Self::ExportInvalidField,
        Self::ExportInvalidLayout,
        Self::ExportInvalidLine,
        Self::ExportInvalidSamples,
        Self::ExportMesh,
        Self::ExportNeedsLine,
        Self::ExportNoField,
        Self::FileExists,
        Self::FluidInvalid,
        Self::FluidInvalidViscosity,
        Self::FluidInvalidViscosityModel,
        Self::InitialInvalid,
        Self::IoRead,
        Self::IoWrite,
        Self::MeshInvalid,
        Self::ObstacleInvalid,
        Self::ObstacleNotFound,
        Self::ParticleInvalid,
        Self::PorousInvalid,
        Self::PorousNotFound,
        Self::PressureInvalid,
        Self::ProbeInvalid,
        Self::ProbeNotFound,
        Self::ReferenceInvalid,
        Self::ScalarInvalid,
        Self::SolverInvalid,
        Self::SolverNonFinite,
        Self::SolverUnstable,
        Self::ThermalInvalid,
        Self::TimeInvalid,
        Self::TransientInvalid,
        Self::TurbulenceInvalid,
        Self::WallFunctionInvalid,
    ];

    /// Returns the stable code string of this kind.
    pub const fn code(self) -> &'static str {
        match self {
            Self::BoundaryInvalid => "boundary/invalid",
            Self::BuoyancyInvalid => "buoyancy/invalid",
            Self::CapabilityNotImplemented => "capability/not-implemented",
            Self::CheckpointInvalid => "checkpoint/invalid",
            Self::CheckpointIo => "checkpoint/io",
            Self::CheckpointMismatch => "checkpoint/mismatch",
            Self::CliInvalidBoundaryKind => "cli/invalid-boundary-kind",
            Self::CliInvalidConvectionScheme => "cli/invalid-convection-scheme",
            Self::CliInvalidInletProfile => "cli/invalid-inlet-profile",
            Self::CliInvalidLine => "cli/invalid-line",
            Self::CliInvalidNumber => "cli/invalid-number",
            Self::CliInvalidObstacleKind => "cli/invalid-obstacle-kind",
            Self::CliInvalidSeed => "cli/invalid-seed",
            Self::CliInvalidSide => "cli/invalid-side",
            Self::CliInvalidTimeScheme => "cli/invalid-time-scheme",
            Self::CliInvalidTimeSeries => "cli/invalid-time-series",
            Self::CliInvalidTurbulenceModel => "cli/invalid-turbulence-model",
            Self::CliInvalidUnits => "cli/invalid-units",
            Self::CliMissingArgument => "cli/missing-argument",
            Self::CliMissingOption => "cli/missing-option",
            Self::CliMissingValue => "cli/missing-value",
            Self::CliUnknownCommand => "cli/unknown-command",
            Self::CliUnknownFormat => "cli/unknown-format",
            Self::CliUnknownOption => "cli/unknown-option",
            Self::DocumentFormat => "document/format",
            Self::DocumentNoPath => "document/no-path",
            Self::DocumentParse => "document/parse",
            Self::DocumentSerialize => "document/serialize",
            Self::DocumentVersion => "document/version",
            Self::ExportInvalidField => "export/invalid-field",
            Self::ExportInvalidLayout => "export/invalid-layout",
            Self::ExportInvalidLine => "export/invalid-line",
            Self::ExportInvalidSamples => "export/invalid-samples",
            Self::ExportMesh => "export/mesh",
            Self::ExportNeedsLine => "export/needs-line",
            Self::ExportNoField => "export/no-field",
            Self::FileExists => "file/exists",
            Self::FluidInvalid => "fluid/invalid",
            Self::FluidInvalidViscosity => "fluid/invalid-viscosity",
            Self::FluidInvalidViscosityModel => "fluid/invalid-viscosity-model",
            Self::InitialInvalid => "initial/invalid",
            Self::IoRead => "io/read",
            Self::IoWrite => "io/write",
            Self::MeshInvalid => "mesh/invalid",
            Self::ObstacleInvalid => "obstacle/invalid",
            Self::ObstacleNotFound => "obstacle/not-found",
            Self::ParticleInvalid => "particle/invalid",
            Self::PorousInvalid => "porous/invalid",
            Self::PorousNotFound => "porous/not-found",
            Self::PressureInvalid => "pressure/invalid",
            Self::ProbeInvalid => "probe/invalid",
            Self::ProbeNotFound => "probe/not-found",
            Self::ReferenceInvalid => "reference/invalid",
            Self::ScalarInvalid => "scalar/invalid",
            Self::SolverInvalid => "solver/invalid",
            Self::SolverNonFinite => "solver/non-finite",
            Self::SolverUnstable => "solver/unstable",
            Self::ThermalInvalid => "thermal/invalid",
            Self::TimeInvalid => "time/invalid",
            Self::TransientInvalid => "transient/invalid",
            Self::TurbulenceInvalid => "turbulence/invalid",
            Self::WallFunctionInvalid => "wallFunction/invalid",
        }
    }

    /// Resolves a stable code string back to its kind.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.code() == code)
    }
}

/// A stable, machine-readable error.
///
/// `code` is the contract used by the CLI and by callers; `message` is meant
/// for humans and may change. Exit code conventions of the `ocfd` binary are:
/// `0` success, `1` input/validation/IO error, `2` capability not implemented.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CfdError {
    kind: CfdErrorKind,
    /// Human readable explanation.
    pub message: String,
}

impl CfdError {
    /// Creates an error with a stable kind and a human readable message.
    pub fn new(kind: CfdErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    /// Returns the stable error code such as `mesh/invalid`.
    pub fn code(&self) -> &'static str {
        self.kind.code()
    }

    /// Returns the process exit code that corresponds to this error.
    pub fn exit_code(&self) -> i32 {
        if self.kind.code().starts_with("capability/") {
            2
        } else {
            1
        }
    }
}

impl Serialize for CfdError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("CfdError", 2)?;
        state.serialize_field("code", self.code())?;
        state.serialize_field("message", &self.message)?;
        state.end()
    }
}

impl fmt::Display for CfdError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code(), self.message)
    }
}

impl std::error::Error for CfdError {}

#[cfg(test)]
#[path = "../tests/unit/error.rs"]
mod tests;
