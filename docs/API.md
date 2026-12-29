# API guide

### Axial derivative convention

For [the polar rate case](science/REVIEW-043.md), choose
`state_columns_with_axial_derivatives` with the same arguments as
`state_columns`. When both vectors are axial and Z is negative, the
profile returns −VZ for radius or polar altitude. Rectangular and
cylindrical Z retain VZ. The original functions keep all pinned N0067
values. The opt-in call rejects nonfinite inputs and outputs. Axial
planetodetic and planetographic heights require a surface or exterior
point on either half-axis. An interior request returns GeoError::BadSearch.
The profile does not resolve the longitude singularity or correct a
velocity model.

Use the generated API reference with cargo doc --open. The crate uses std and forbids unsafe Rust. It is not a no_std implementation.

## Text planetary constants

`Pck::from_text` and text file loads require a completed assignment in
an active data section. An intentionally empty pool uses `Pck::default()`.
The incremental `Pck::furnsh` call still allows an inactive input. A native
pool can preserve earlier assignments on a later error. Discard that pool
if the operation requires atomic loading.

For project replay, verify each file's digest independently, then pass
the same UTF-8 text to `TextPck::parse_standalone`. Use the exact NAIF
body ID with `checked_gm` (km³/s²) or `checked_radii` (km in source order).
For each variable, walk sources from highest to lowest priority. Stop at
the first value or error. Continue only on `Ok(None)`. A source with
`+=` cannot be assigned to a single digest under this contract.

### Standalone constant records

Each successful `TextPck` owns the conversion words. `array(name)` borrows
a final numeric array and returns no array for absent and opaque values.
Use `gm_record(body)` and `radii_record(body)` to distinguish absence from
an invalid type or length. Each borrowed `PckConstantRecord` pairs
`tokens[i]` with `values[i].to_bits()` in assignment order. A finite word
can be zero or negative. Always use the checked queries for selection.

For an offline audit call `constant_records()`. All final names that start
with BODY and end with _GM or _RADII are checked in bytewise name order.
Use the canonical decimal spelling of an i32 body ID, with no leading
plus, padded zeros or negative zero. An inventory error does not change
unrelated individual queries. The empty inventory is valid for an
orientation-only source. See [REVIEW-042](science/REVIEW-042.md).

The standalone reader converts decimal tokens with Rust binary64
rounding. The native `Pck` API retains its separate numerical profile.
Record which API ran. See [REVIEW-041](science/REVIEW-041.md) for the
supported subset and independent comparisons.

## CK search history

`CkKernel` preserves native query history by default. Keep the original
call sequence and file order when comparing archived native observations.
For replayable single requests, select independent mode once after loading.

```rust,no_run
use stkcraft_geocalc::ck::CkKernel;
let ck = CkKernel::open("tests/golden/ck6.bc")?
    .with_checked_quaternions()
    .with_independent_queries();
let sample = ck.ckgpav(-760015, 201.0, 0.0, 1)?;
# Ok::<(), stkcraft_geocalc::GeoError>(())
```

The example uses a synthetic file, encoded ticks and J2000 axes. A hit
contains the selected tick and a reference-to-instrument rotation. Angular
velocity is expressed in reference axes in rad/s. A miss returns `Ok(None)`.
The independent reader shares immutable images and uses empty search state
on each call. It leaves earlier native clones intact. This option is separate
from quaternion handling. See [REVIEW-040](science/REVIEW-040.md).

## Geometric and apparent states

```rust,no_run
use stkcraft_geocalc::{Aberration, SpkKernel};

let kernel = SpkKernel::open("de442.bsp")?;
let geometric = kernel.state(301, 399, 0.0)?;
let apparent = kernel.state_corrected(301, 399, 0.0, Aberration::ConvergedLightTimeStellar)?;
assert!(geometric.position.iter().all(|v| v.is_finite()));
assert!(apparent.light_time > 0.0);
# Ok::<(), stkcraft_geocalc::GeoError>(())
```

Positions are kilometres; velocities are kilometres per second. Input et is TDB seconds past J2000, not UTC, Unix time or a Julian Date. Convert calendar times through the distinct STKCraft-time NAIF contract.

SpkKernel::open_all preserves file load order. Later applicable files/segments take priority. Type-10 TLE segments require attach_lsk. Context-free methods support built-in inertial segment references; rotating source references require the explicit Frames/PCK methods.

SPK10 uses Time's explicit native scalar JDUTC path, including historical packet epochs, without an integer Epoch/civil-calendar reconstruction. Supply the original LSK with IERS-only/TableDriven settings. SOFA/frozen policies now return explicit model errors. See [the exact historical SPK10 scope](reference/SPK10_TIME_SCOPE.md).

## Frames and the position/state distinction

Use Frames::open or furnsh for FK definitions, Pck::open_all for text/binary PCK, attach_ck for attitudes, attach_sclk for spacecraft-clock context, and attach_spk(Arc<SpkKernel>) for ephemeris-defined frames.

- position_in_frame follows SPKGPS/REFCHG.
- position_corrected_in_frame follows SPKEZP/SPKAPO and returns position plus light time.
- state_in_frame follows SPKGEO/FRMCHG.
- apparent_state_in with FrameSource::Named follows SPKEZR and returns the full state and correction rates.
- Frames::pxform_in is rotation-only. pxform_with_derivative supplies a state transform. Their rotation blocks can differ by a binary64 interval for dynamic definitions; do not interchange them.

## Shapes and surfaces

Pck supplies radii and orientation constants. The surface module exposes sub_observer_geometry_in, sub_solar_geometry_in, surface_intercept_geometry_in and illumination_geometry_in for ellipsoids.

For type-2 DSK, load a DskSet in file order and select SurfaceModel::DskUnprioritized with explicit numeric surface IDs. Use surface_intercept_geometry_with_model_in, sub_observer_dsk_geometry_in, sub_solar_dsk_geometry_in and illumination_geometry_with_model_in. DskSubPointMethod::Nadir and ::Intercept have distinct native meanings; an ellipsoid NearPoint option is not renamed into DSK Nadir.

For method strings, load text kernels containing `NAIF_SURFACE_NAME`,
`NAIF_SURFACE_CODE` and `NAIF_SURFACE_BODY` into the `Pck` pool and keep one
`SurfaceNameResolver` for each independent pool history. `parse_surface_method`
resolves the names or numeric IDs in a SPICE method string; its caller supplies
the receiving operation's surface-list limit. It parses shared syntax, so each
operation must still validate its own permitted method clauses.
`surface_coordinates::latitudinal_surface_points_with_method_in` applies this
to LATSRF. `surface::surface_intercept_geometry_with_method_in` applies it to
SINCPT with a J2000 ray and returns `None` for a miss. Both accept an explicit
`DskSet`, including an empty set when no DSK is loaded. Their method and
geometry errors preserve tested SPICE short symbols. CLI and MCP DSK method
selection is not yet provided. See the [native capture scope](review-2026-11-12/surface-names/README.md).

latitudinal_surface_points_in constructs LATSRF points from longitude/latitude pairs in radians, using an explicit SurfaceModel, target frame and epoch. surface_intercept_geometries_with_model_in resolves a typed RayDirection and returns one Option<SurfaceGeometry> per ray: None preserves a missing intercept, including its position in the ray sequence. SurfaceGeometry reports the SINCPT vector norm as distance and that distance divided by CLIGHT as light_time.

find_occultation_with_models_in accepts an OccultationModel for each target: Point or Surface { frame, model }. A DSK requires the other target to be a point, and any point requires OccultationType::Any. Both occulted points and foreground point transits use the native depth tests. See [the independent model scope](reference/DSK_MODEL_SCOPE.md) for tested inputs and remaining limits. These additions do not extend the CLI/MCP schemas implicitly.

DskHit::plate_id preserves the native aggregate IC output; geometric_plate_id identifies the plate that generated the winning intercept. See the [DSK evidence](https://github.com/spacelibres/STKCraft-Geocalc/blob/v0.1.8/docs/review-2026-11-11/dsk-exact.md) for the native metadata quirk.

## Search and other calculations

finder and gf_constraints implement scalar relations, RANGE scheduling, confinement and interval processing. Supply the same search step, convergence inputs and windows used by the native reference. Other public modules provide orbital elements, pointing, coordinate representations, FOV, occultation, tangent points and point-location states.

`angular_size_extents` returns full ellipse-axis angular widths inferred from
the retained WebGeocalc limb-size outputs. `angular_size_center_ray_extents`
returns the distinct CSPICE ZZASRYEL angular extrema around the center ray.
`angular_size_extents_in` accepts an explicit target-centered body-fixed frame
and evaluates it at the aberration-corrected target epoch.
The two definitions can differ for an oblate body. WebGeocalc returns rounded
numbers, so matching its displayed values does not establish bitwise equality
with its unpublished internal results. See the
[feature verification ledger](WGC_FEATURE_VERIFICATION.md) for tested cases.

Read [the remaining scope](STRICT_REMAINING_GAPS.md) before choosing a shape or frame combination. Unsupported inputs return GeoError; missing data is not replaced with an approximate model.
