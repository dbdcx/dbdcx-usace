//! USACE: U.S. Dams, Levees and Ports. layers.rs has the layers of an ArcGIS server, and layer.rs their table function.
//!
//! A port of functions of the DuckDB extension opendata (https://github.com/am2222/duckdb-opendata), MIT license,
//! Copyright 2026 The duckdb-opendata contributors.

mod features;
mod geometry;
mod http;
mod layer;
mod layers;
mod pages;
mod value;

use layer::ReadLayer;

dbdcx::export! {
    table "usace_dams" => ReadLayer,
    table "usace_levees_boreholes" => ReadLayer,
    table "usace_levees_levee_stations" => ReadLayer,
    table "usace_levees_piezometers" => ReadLayer,
    table "usace_levees_pipe_gates" => ReadLayer,
    table "usace_levees_pump_stations" => ReadLayer,
    table "usace_levees_relief_wells" => ReadLayer,
    table "usace_levees_crossings" => ReadLayer,
    table "usace_levees_alignment_lines" => ReadLayer,
    table "usace_levees_closure_structures" => ReadLayer,
    table "usace_levees_cross_sections" => ReadLayer,
    table "usace_levees_embankments" => ReadLayer,
    table "usace_levees_floodwalls" => ReadLayer,
    table "usace_levees_frm_lines" => ReadLayer,
    table "usace_levees_pipes" => ReadLayer,
    table "usace_levees_system_routes" => ReadLayer,
    table "usace_levees_toe_drains" => ReadLayer,
    table "usace_levees_berms" => ReadLayer,
    table "usace_levees_leveed_areas" => ReadLayer,
    table "usace_locks" => ReadLayer,
    table "usace_ports" => ReadLayer,
}
