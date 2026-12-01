//! Thin Node-API surface for OpenCFD.
//!
//! Every export performs one orthogonal operation and returns a JSON string or
//! boolean, so the TypeScript package owns argument parsing, help text and exit
//! codes. The actual document editing, validation, solving and export live in
//! `cfd-model` through [`OpenCfd`], which the CLI uses as well.
//!
//! Sessions are process-wide and addressed by an opaque handle. A handle
//! returned by `create` or `open` stays valid until `close` releases it.

#![deny(missing_docs)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use cfd_model::{
    BoundaryKind, CfdError, ConvectionScheme, ExportField, ExportFormat, ExportLayout,
    InletProfile, Obstacle, OpenCfd, OpenCfdOptions, PorousRegion, Probe, ProfileLine,
    ScalarSource, Side, SolveOptions, ThermalConfig, TimeScheme, TransientInlet, TurbulenceModel,
    ViscosityModel, WallFunction,
};
use serde_json::{json, Value};
use wae::{function, register_module, CallContext, Error, JsValue, Result};

static SESSIONS: Mutex<Option<HashMap<u64, OpenCfd>>> = Mutex::new(None);
static NEXT_HANDLE: AtomicU64 = AtomicU64::new(1);

fn store() -> MutexGuard<'static, Option<HashMap<u64, OpenCfd>>> {
    SESSIONS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn insert(session: OpenCfd) -> u64 {
    let handle = NEXT_HANDLE.fetch_add(1, Ordering::Relaxed);
    store()
        .get_or_insert_with(HashMap::new)
        .insert(handle, session);
    handle
}

fn with_session<T>(
    handle: u64,
    work: impl FnOnce(&mut OpenCfd) -> std::result::Result<T, CfdError>,
) -> Result<T> {
    let mut guard = store();
    let sessions = guard.get_or_insert_with(HashMap::new);
    let session = sessions.get_mut(&handle).ok_or_else(|| {
        Error::new(format!(
            "session/handle-unknown: no OpenCFD session is open with handle {handle}"
        ))
    })?;
    work(session).map_err(fail)
}

fn fail(error: CfdError) -> Error {
    Error::new(format!("{}: {}", error.code(), error.message))
}

fn argument(ctx: &CallContext, index: usize) -> Result<JsValue> {
    ctx.args()
        .get(index)
        .copied()
        .ok_or_else(|| Error::new("session/argument-invalid: a required argument is missing"))
}

fn text(ctx: &CallContext, index: usize) -> Result<String> {
    argument(ctx, index)?.as_string()
}

fn optional_text(ctx: &CallContext, index: usize) -> Result<Option<String>> {
    match ctx.args().get(index).copied() {
        Some(value) if !value.is_undefined()? => Ok(Some(value.as_string()?)),
        _ => Ok(None),
    }
}

fn number(ctx: &CallContext, index: usize) -> Result<f64> {
    argument(ctx, index)?.as_f64()
}

fn boolean(ctx: &CallContext, index: usize) -> Result<bool> {
    argument(ctx, index)?.as_bool()
}

fn optional_number(ctx: &CallContext, index: usize) -> Result<Option<f64>> {
    match ctx.args().get(index).copied() {
        Some(value) if !value.is_undefined()? => Ok(Some(value.as_f64()?)),
        _ => Ok(None),
    }
}

fn unsigned(ctx: &CallContext, index: usize) -> Result<usize> {
    let raw = argument(ctx, index)?.as_i64()?;
    usize::try_from(raw).map_err(|_| {
        Error::new("session/argument-invalid: the value must be a non-negative integer")
    })
}

fn optional_unsigned(ctx: &CallContext, index: usize) -> Result<Option<usize>> {
    match ctx.args().get(index).copied() {
        Some(value) if !value.is_undefined()? => {
            let raw = value.as_i64()?;
            usize::try_from(raw).map(Some).map_err(|_| {
                Error::new("session/argument-invalid: the value must be a non-negative integer")
            })
        }
        _ => Ok(None),
    }
}

fn handle(ctx: &CallContext, index: usize) -> Result<u64> {
    let raw = argument(ctx, index)?.as_i64()?;
    u64::try_from(raw).map_err(|_| {
        Error::new("session/argument-invalid: the session handle must be a non-negative integer")
    })
}

fn respond(ctx: &CallContext, value: &Value) -> Result<JsValue> {
    ctx.env().string(&value.to_string())
}

/// Library version of the native binding.
#[function]
fn version(ctx: CallContext) -> Result<JsValue> {
    ctx.env().string(env!("CARGO_PKG_VERSION"))
}

/// Reports the solver and IO capability matrix of the installed engine.
#[function]
fn capabilities(ctx: CallContext) -> Result<JsValue> {
    let session = OpenCfd::new(OpenCfdOptions::default());
    ctx.env().string(session.capabilities())
}

/// Creates the default cavity case at `path` and returns `{ handle, document }`.
#[function]
fn create(ctx: CallContext) -> Result<JsValue> {
    let path = text(&ctx, 0)?;
    let mut session = OpenCfd::new(OpenCfdOptions::default());
    let document = session.create(Path::new(&path)).map_err(fail)?;
    let handle = insert(session);
    respond(&ctx, &json!({ "handle": handle, "document": document }))
}

/// Opens an existing `.ocfd` document and returns `{ handle, document }`.
#[function]
fn open(ctx: CallContext) -> Result<JsValue> {
    let path = text(&ctx, 0)?;
    let mut session = OpenCfd::new(OpenCfdOptions::default());
    let document = session.open(Path::new(&path)).map_err(fail)?;
    let handle = insert(session);
    respond(&ctx, &json!({ "handle": handle, "document": document }))
}

/// Validates and writes one session document, optionally to a new path.
#[function]
fn save(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let target = optional_text(&ctx, 1)?;
    let report = with_session(handle, |session| {
        session.save(target.as_deref().map(Path::new))
    })?;
    respond(&ctx, &json!(report))
}

/// Sets the structured mesh of one session document.
#[function]
fn mesh_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let nx = unsigned(&ctx, 1)?;
    let ny = unsigned(&ctx, 2)?;
    let length_x = number(&ctx, 3)?;
    let length_y = number(&ctx, 4)?;
    let summary = with_session(handle, |session| {
        session.mesh_set(nx, ny, length_x, length_y)
    })?;
    respond(&ctx, &json!(summary))
}

/// Sets density, dynamic viscosity and (optionally) the apparent-viscosity
/// model of one session document.
///
/// When the model argument is absent the constant Newtonian fields are written
/// without touching the stored model.
#[function]
fn fluid_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let density = number(&ctx, 1)?;
    let viscosity = number(&ctx, 2)?;
    let model = optional_text(&ctx, 3)?;
    let summary = match model {
        Some(raw) => {
            let viscosity_model = raw.parse::<ViscosityModel>().map_err(fail)?;
            let consistency = optional_number(&ctx, 4)?;
            let power = optional_number(&ctx, 5)?;
            let min_viscosity = optional_number(&ctx, 6)?;
            let max_viscosity = optional_number(&ctx, 7)?;
            with_session(handle, |session| {
                session.fluid_set_with_model(
                    density,
                    viscosity,
                    viscosity_model,
                    consistency,
                    power,
                    min_viscosity,
                    max_viscosity,
                )
            })?
        }
        None => with_session(handle, |session| session.fluid_set(density, viscosity))?,
    };
    respond(&ctx, &json!(summary))
}

/// Sets time integration settings of one session document.
#[function]
fn time_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let dt = number(&ctx, 1)?;
    let steps = unsigned(&ctx, 2)?;
    let pressure_iterations = unsigned(&ctx, 3)?;
    let tolerance = optional_number(&ctx, 4)?;
    let summary = with_session(handle, |session| {
        session.time_set(dt, steps, pressure_iterations, tolerance)
    })?;
    respond(&ctx, &json!(summary))
}

/// Sets the explicit time integration scheme of one session document.
#[function]
fn time_scheme_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let scheme = text(&ctx, 1)?.parse::<TimeScheme>().map_err(fail)?;
    let summary = with_session(handle, |session| session.time_scheme_set(scheme))?;
    respond(&ctx, &json!(summary))
}

/// Enables or disables adaptive time stepping of one session document.
#[function]
fn time_adaptive_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let enabled = boolean(&ctx, 1)?;
    let target_cfl = optional_number(&ctx, 2)?;
    let summary = with_session(handle, |session| {
        session.time_adaptive_set(enabled, target_cfl)
    })?;
    respond(&ctx, &json!(summary))
}

/// Sets one boundary of one session document.
#[function]
fn boundary_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let side = text(&ctx, 1)?.parse::<Side>().map_err(fail)?;
    let kind = text(&ctx, 2)?.parse::<BoundaryKind>().map_err(fail)?;
    let u = optional_number(&ctx, 3)?;
    let v = optional_number(&ctx, 4)?;
    let pressure = optional_number(&ctx, 5)?;
    let summary = with_session(handle, |session| {
        session.boundary_set(side, kind, u, v, pressure)
    })?;
    respond(&ctx, &json!(summary))
}

/// Returns the four side boundary conditions of one session document.
#[function]
fn boundary_list(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let boundaries = with_session(handle, |session| Ok(session.boundary_list()))?;
    respond(&ctx, &json!(boundaries))
}

/// Resets one side or every side to a stationary wall.
#[function]
fn boundary_reset(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let side = match optional_text(&ctx, 1)? {
        Some(value) => Some(value.parse::<Side>().map_err(fail)?),
        None => None,
    };
    let summary = with_session(handle, |session| session.boundary_reset(side))?;
    respond(&ctx, &json!(summary))
}

/// Sets the normal-velocity profile of one inlet side.
#[function]
fn boundary_profile_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let side = text(&ctx, 1)?.parse::<Side>().map_err(fail)?;
    let profile = text(&ctx, 2)?.parse::<InletProfile>().map_err(fail)?;
    let exponent = optional_number(&ctx, 3)?;
    let summary = with_session(handle, |session| {
        session.boundary_profile_set(side, profile, exponent)
    })?;
    respond(&ctx, &json!(summary))
}

/// Validates one session document and returns its summary.
#[function]
fn validate(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let summary = with_session(handle, |session| session.validate())?;
    respond(&ctx, &json!(summary))
}

/// Measures the mesh quality of one session document.
#[function]
fn mesh_quality(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let report = with_session(handle, |session| session.mesh_quality())?;
    respond(&ctx, &json!(report))
}

/// Reports the derived Reynolds number of one session document.
#[function]
fn reynolds(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let report = with_session(handle, |session| session.reynolds())?;
    respond(&ctx, &json!(report))
}

/// Reports the explicit time-step stability limits of one session document.
#[function]
fn stability(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let report = with_session(handle, |session| session.stability())?;
    respond(&ctx, &json!(report))
}

/// Appends one solid obstacle from a JSON request and returns the summary.
#[function]
fn obstacle_add(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let request = text(&ctx, 1)?;
    let obstacle = serde_json::from_str::<Obstacle>(&request).map_err(|error| {
        Error::new(format!(
            "session/argument-invalid: cannot decode the obstacle request: {error}"
        ))
    })?;
    let summary = with_session(handle, |session| session.obstacle_add(obstacle))?;
    respond(&ctx, &json!(summary))
}

/// Returns the solid obstacles of one session document as a JSON array.
#[function]
fn obstacle_list(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let obstacles = with_session(handle, |session| Ok(session.obstacle_list()))?;
    respond(&ctx, &json!(obstacles))
}

/// Removes the first solid obstacle with `id` and returns the summary.
#[function]
fn obstacle_remove(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let id = text(&ctx, 1)?;
    let summary = with_session(handle, |session| session.obstacle_remove(&id))?;
    respond(&ctx, &json!(summary))
}

/// Replaces one solid obstacle from a JSON request and returns the summary.
#[function]
fn obstacle_update(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let id = text(&ctx, 1)?;
    let request = text(&ctx, 2)?;
    let obstacle = serde_json::from_str::<Obstacle>(&request).map_err(|error| {
        Error::new(format!(
            "session/argument-invalid: cannot decode the obstacle request: {error}"
        ))
    })?;
    let summary = with_session(handle, |session| session.obstacle_update(&id, obstacle))?;
    respond(&ctx, &json!(summary))
}

/// Appends one porous region from a JSON request and returns the summary.
#[function]
fn porous_add(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let request = text(&ctx, 1)?;
    let region = serde_json::from_str::<PorousRegion>(&request).map_err(|error| {
        Error::new(format!(
            "session/argument-invalid: cannot decode the porous region request: {error}"
        ))
    })?;
    let summary = with_session(handle, |session| session.porous_add(region))?;
    respond(&ctx, &json!(summary))
}

/// Returns the porous regions of one session document as a JSON array.
#[function]
fn porous_list(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let regions = with_session(handle, |session| Ok(session.porous_list()))?;
    respond(&ctx, &json!(regions))
}

/// Removes the first porous region with `id` and returns the summary.
#[function]
fn porous_remove(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let id = text(&ctx, 1)?;
    let summary = with_session(handle, |session| session.porous_remove(&id))?;
    respond(&ctx, &json!(summary))
}

/// Appends one point monitor from a JSON request and returns the summary.
#[function]
fn probe_add(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let request = text(&ctx, 1)?;
    let probe = serde_json::from_str::<Probe>(&request).map_err(|error| {
        Error::new(format!(
            "session/argument-invalid: cannot decode the probe request: {error}"
        ))
    })?;
    let summary = with_session(handle, |session| session.probe_add(probe))?;
    respond(&ctx, &json!(summary))
}

/// Returns the point monitors of one session document as a JSON array.
#[function]
fn probe_list(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let probes = with_session(handle, |session| Ok(session.probe_list()))?;
    respond(&ctx, &json!(probes))
}

/// Removes every point monitor and returns the summary.
#[function]
fn probe_clear(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let summary = with_session(handle, |session| session.probe_clear())?;
    respond(&ctx, &json!(summary))
}

/// Moves one point monitor and returns the summary.
#[function]
fn probe_update(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let id = text(&ctx, 1)?;
    let x = number(&ctx, 2)?;
    let y = number(&ctx, 3)?;
    let summary = with_session(handle, |session| session.probe_update(&id, x, y))?;
    respond(&ctx, &json!(summary))
}

/// Removes one point monitor and returns the summary.
#[function]
fn probe_remove(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let id = text(&ctx, 1)?;
    let summary = with_session(handle, |session| session.probe_remove(&id))?;
    respond(&ctx, &json!(summary))
}

/// Appends one volumetric scalar source and returns the summary.
#[function]
fn scalar_source_add(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let request = text(&ctx, 1)?;
    let source = serde_json::from_str::<ScalarSource>(&request).map_err(|error| {
        Error::new(format!(
            "session/argument-invalid: cannot decode the scalar source request: {error}"
        ))
    })?;
    let summary = with_session(handle, |session| session.scalar_source_add(source))?;
    respond(&ctx, &json!(summary))
}

/// Returns the volumetric scalar sources of one session document.
#[function]
fn scalar_source_list(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let sources = with_session(handle, |session| Ok(session.scalar_source_list()))?;
    respond(&ctx, &json!(sources))
}

/// Removes every volumetric scalar source and returns the summary.
#[function]
fn scalar_source_clear(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let summary = with_session(handle, |session| session.scalar_source_clear())?;
    respond(&ctx, &json!(summary))
}

/// Adds or replaces one transient inlet time series and returns the summary.
#[function]
fn transient_inlet_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let request = text(&ctx, 1)?;
    let inlet = serde_json::from_str::<TransientInlet>(&request).map_err(|error| {
        Error::new(format!(
            "session/argument-invalid: cannot decode the transient inlet request: {error}"
        ))
    })?;
    let summary = with_session(handle, |session| session.transient_inlet_set(inlet))?;
    respond(&ctx, &json!(summary))
}

/// Returns the transient inlet time series of one session document.
#[function]
fn transient_inlet_list(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let inlets = with_session(handle, |session| Ok(session.transient_inlet_list()))?;
    respond(&ctx, &json!(inlets))
}

/// Removes every transient inlet time series and returns the summary.
#[function]
fn transient_inlet_clear(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let summary = with_session(handle, |session| session.transient_inlet_clear())?;
    respond(&ctx, &json!(summary))
}

/// Configures passive scalar transport and returns the summary.
#[function]
fn scalar_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let diffusivity = number(&ctx, 1)?;
    let initial = optional_number(&ctx, 2)?;
    let inlet = optional_number(&ctx, 3)?;
    let summary = with_session(handle, |session| {
        session.scalar_set(diffusivity, initial, inlet)
    })?;
    respond(&ctx, &json!(summary))
}

/// Configures the eddy-viscosity turbulence model and returns the summary.
#[function]
fn turbulence_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let model = text(&ctx, 1)?.parse::<TurbulenceModel>().map_err(fail)?;
    let nu_t = number(&ctx, 2)?;
    let mixing_length = number(&ctx, 3)?;
    let k = optional_number(&ctx, 4)?;
    let epsilon = optional_number(&ctx, 5)?;
    let summary = with_session(handle, |session| {
        session.turbulence_set(model, nu_t, mixing_length, k, epsilon)
    })?;
    respond(&ctx, &json!(summary))
}

/// Configures Boussinesq buoyancy and returns the summary.
#[function]
fn buoyancy_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let beta = number(&ctx, 1)?;
    let t_ref = number(&ctx, 2)?;
    let gx = number(&ctx, 3)?;
    let gy = number(&ctx, 4)?;
    let summary = with_session(handle, |session| session.buoyancy_set(beta, t_ref, gx, gy))?;
    respond(&ctx, &json!(summary))
}

/// Selects the convective discretisation and returns the summary.
#[function]
fn convection_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let scheme = text(&ctx, 1)?.parse::<ConvectionScheme>().map_err(fail)?;
    let summary = with_session(handle, |session| session.convection_set(scheme))?;
    respond(&ctx, &json!(summary))
}

/// Sets the uniform imposed pressure gradient and returns the summary.
#[function]
fn pressure_gradient_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let dpdx = number(&ctx, 1)?;
    let dpdy = number(&ctx, 2)?;
    let summary = with_session(handle, |session| session.pressure_gradient_set(dpdx, dpdy))?;
    respond(&ctx, &json!(summary))
}

/// Sets force and moment reference quantities and returns the summary.
#[function]
fn reference_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let velocity = optional_number(&ctx, 1)?;
    let area = optional_number(&ctx, 2)?;
    let length = optional_number(&ctx, 3)?;
    let summary = with_session(handle, |session| {
        session.reference_set(velocity, area, length)
    })?;
    respond(&ctx, &json!(summary))
}

/// Configures thermal boundaries and source from a JSON request.
///
/// The optional diffusivity replaces the scalar transport coefficient before
/// the thermal section is written; thermal validation stays in the model.
#[function]
fn thermal_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let request = text(&ctx, 1)?;
    let thermal = serde_json::from_str::<ThermalConfig>(&request).map_err(|error| {
        Error::new(format!(
            "session/argument-invalid: cannot decode the thermal request: {error}"
        ))
    })?;
    let diffusivity = optional_number(&ctx, 2)?;
    let summary = with_session(handle, |session| session.thermal_set(thermal, diffusivity))?;
    respond(&ctx, &json!(summary))
}

/// Configures the log-law wall function; omitted values keep the model defaults.
#[function]
fn wall_function_set(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let defaults = WallFunction::default();
    let kappa = optional_number(&ctx, 1)?.unwrap_or(defaults.kappa);
    let intercept = optional_number(&ctx, 2)?.unwrap_or(defaults.intercept);
    let min_y_plus = optional_number(&ctx, 3)?.unwrap_or(defaults.min_y_plus);
    let summary = with_session(handle, |session| {
        session.wall_function_set(kappa, intercept, min_y_plus)
    })?;
    respond(&ctx, &json!(summary))
}

/// Removes the wall function and returns the summary.
#[function]
fn wall_function_clear(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let summary = with_session(handle, |session| session.wall_function_clear())?;
    respond(&ctx, &json!(summary))
}

/// Solves one session document with optional solve-time overrides.
#[function]
fn solve(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let options = SolveOptions {
        steps: optional_unsigned(&ctx, 1)?,
        tolerance: optional_number(&ctx, 2)?,
        check_every: optional_unsigned(&ctx, 3)?,
    };
    let restart = optional_text(&ctx, 4)?.map(PathBuf::from);
    let checkpoint = optional_text(&ctx, 5)?.map(PathBuf::from);
    let report = with_session(handle, |session| {
        session.solve_with_checkpoint(&options, restart.as_deref(), checkpoint.as_deref())
    })?;
    respond(&ctx, &json!(report))
}

/// Solves and exports one session document as CSV, VTK, SVG or contours.
///
/// `field` affects SVG and contour output and defaults to `pressure`. `layout`
/// selects cell-centred or node-sampled CSV/VTK data and defaults to `cell`.
#[function]
fn export(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let format = text(&ctx, 1)?.parse::<ExportFormat>().map_err(fail)?;
    let out = text(&ctx, 2)?;
    let field = match optional_text(&ctx, 3)? {
        Some(value) => value.parse::<ExportField>().map_err(fail)?,
        None => ExportField::Pressure,
    };
    let layout = match optional_text(&ctx, 4)? {
        Some(value) => value.parse::<ExportLayout>().map_err(fail)?,
        None => ExportLayout::Cell,
    };
    let report = with_session(handle, |session| {
        session.export_field_with_layout(format, Path::new(&out), field, layout)
    })?;
    respond(&ctx, &json!(report))
}

/// Solves and samples one field along a straight segment.
///
/// Arguments are the handle, output path, `x0`, `y0`, `x1`, `y1`, the sample
/// count and an optional field identifier. The field defaults to `speed`.
#[function]
fn export_profile(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let out = text(&ctx, 1)?;
    let line = ProfileLine::new(
        number(&ctx, 2)?,
        number(&ctx, 3)?,
        number(&ctx, 4)?,
        number(&ctx, 5)?,
    );
    let samples = unsigned(&ctx, 6)?;
    let field = match optional_text(&ctx, 7)? {
        Some(value) => value.parse::<ExportField>().map_err(fail)?,
        None => ExportField::Speed,
    };
    let report = with_session(handle, |session| {
        session.export_profile(Path::new(&out), line, samples, field)
    })?;
    respond(&ctx, &json!(report))
}

/// Solves and writes deterministic per-field statistics as JSON.
#[function]
fn export_statistics(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let out = text(&ctx, 1)?;
    let report = with_session(handle, |session| session.export_statistics(Path::new(&out)))?;
    respond(&ctx, &json!(report))
}

/// Releases one session handle.
#[function]
fn close(ctx: CallContext) -> Result<JsValue> {
    let handle = handle(&ctx, 0)?;
    let removed = store()
        .get_or_insert_with(HashMap::new)
        .remove(&handle)
        .is_some();
    if !removed {
        return Err(Error::new(format!(
            "session/handle-unknown: no OpenCFD session is open with handle {handle}"
        )));
    }
    ctx.env().boolean(true)
}

register_module![
    version,
    capabilities,
    create,
    open,
    save,
    mesh_set,
    fluid_set,
    time_set,
    time_scheme_set,
    time_adaptive_set,
    boundary_set,
    boundary_list,
    boundary_reset,
    boundary_profile_set,
    obstacle_add,
    obstacle_list,
    obstacle_remove,
    obstacle_update,
    porous_add,
    porous_list,
    porous_remove,
    probe_add,
    probe_list,
    probe_clear,
    probe_update,
    probe_remove,
    scalar_set,
    scalar_source_add,
    scalar_source_list,
    scalar_source_clear,
    transient_inlet_set,
    transient_inlet_list,
    transient_inlet_clear,
    turbulence_set,
    thermal_set,
    wall_function_set,
    wall_function_clear,
    buoyancy_set,
    convection_set,
    pressure_gradient_set,
    reference_set,
    validate,
    mesh_quality,
    reynolds,
    stability,
    solve,
    export,
    export_profile,
    export_statistics,
    close
];
