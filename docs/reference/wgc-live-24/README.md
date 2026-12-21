# WebGeocalc example acceptance

Captured on 2026-12-21 from [NAIF WGC2](https://wgc2.jpl.nasa.gov:8443/webgeocalc/api).
SHA256SUMS.txt covers the original JSONL exchanges. From the project root
run python tools/bootstrap_reference.py --kernels-only, then
cargo build --locked --release --features mcp --bins and
python tools/verify_wgc_examples.py. The verifier rebuilds requests from
web/lib/examples.json and runs fresh local calculations. It checks schemas,
row order and 143 displayed cells, with column order, unit and dropped row
negative controls. See target/strict-verification/contract-24.json for
per-field results. This is one case per family. Server kernel bytes and
binary equality cannot be inferred from display equality.

| Family | WGC2 exchange | Display cells |
|---|---|---:|
| Calculator | [angular_separation](angular_separation.jsonl) | 2 |
| Calculator | [angular_size](angular_size.jsonl) | 2 |
| Calculator | [frame_transformation](frame_transformation.jsonl) | 10 |
| Finder | [gf_angular_separation_search](gf_angular_separation_search.jsonl) | 6 |
| Finder | [gf_coordinate_search](gf_coordinate_search.jsonl) | 3 |
| Finder | [gf_distance_search](gf_distance_search.jsonl) | 3 |
| Finder | [gf_illumination_angles_search](gf_illumination_angles_search.jsonl) | 3 |
| Finder | [gf_occultation_search](gf_occultation_search.jsonl) | 3 |
| Finder | [gf_phase_angle_search](gf_phase_angle_search.jsonl) | 3 |
| Finder | [gf_range_rate_search](gf_range_rate_search.jsonl) | 6 |
| Finder | [gf_ray_in_fov_search](gf_ray_in_fov_search.jsonl) | 3 |
| Finder | [gf_sub_point_search](gf_sub_point_search.jsonl) | 3 |
| Finder | [gf_surface_intercept_point_search](gf_surface_intercept_point_search.jsonl) | 3 |
| Finder | [gf_target_in_instrument_fov_search](gf_target_in_instrument_fov_search.jsonl) | 3 |
| Calculator | [illumination_angles](illumination_angles.jsonl) | 8 |
| Calculator | [osculating_elements](osculating_elements.jsonl) | 13 |
| Calculator | [phase_angle](phase_angle.jsonl) | 2 |
| Calculator | [planetocentric_solar_longitude](planetocentric_solar_longitude.jsonl) | 2 |
| Calculator | [pointing_direction](pointing_direction.jsonl) | 4 |
| Calculator | [state_vector](state_vector.jsonl) | 11 |
| Calculator | [sub_observer_point](sub_observer_point.jsonl) | 12 |
| Calculator | [sub_solar_point](sub_solar_point.jsonl) | 11 |
| Calculator | [surface_intercept_point](surface_intercept_point.jsonl) | 12 |
| Calculator | [tangent_point](tangent_point.jsonl) | 15 |
