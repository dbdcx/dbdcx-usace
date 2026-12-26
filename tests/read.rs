//! The functions through `dbdcx-driver`, which answers their requests with the files of tests/answers:
//! the first two features of a query, with shortened geometries.

use std::cell::RefCell;
use std::sync::{Arc, LazyLock};

use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::{Float64Type, Int64Type};
use dbdcx::arrow_array::{Array, ListArray, RecordBatch};
use dbdcx::arrow_schema::DataType;
use dbdcx_driver::{Argument, Call, Extension, Host, HttpRequest, HttpResponse, Kind, Output, Result};

static EXTENSION: LazyLock<Extension> = LazyLock::new(|| {
    let path = std::env::var_os("EXTENSION_WASM").expect("EXTENSION_WASM is set by bazel test");
    Extension::load_file(path).unwrap()
});

/// Answers requests with a function that also gets the number of the requests before, and keeps them.
struct Source<F> {
    answer: F,
    requests: RefCell<Vec<HttpRequest>>,
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Source<F> {
    fn new(answer: F) -> Self {
        Self {
            answer,
            requests: RefCell::default(),
        }
    }
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Host for Source<F> {
    fn http(&self, request: HttpRequest) -> Result<HttpResponse> {
        let count = self.requests.borrow().len();
        self.requests.borrow_mut().push(request.clone());
        Ok((self.answer)(&request, count))
    }
}

fn respond(status: u16, body: impl Into<Vec<u8>>) -> HttpResponse {
    HttpResponse {
        status,
        headers: Vec::new(),
        body: body.into(),
    }
}

fn file(name: &str) -> Vec<u8> {
    std::fs::read(format!("tests/answers/{name}")).unwrap()
}

fn bbox(numbers: &[f64]) -> Argument {
    let numbers = numbers.iter().copied().map(Some);
    Argument::Constant(Arc::new(ListArray::from_iter_primitive::<Float64Type, _, _>([Some(
        numbers,
    )])))
}

fn run(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> Result<Output> {
    let mut call = Call::new(Kind::Table, function);
    call.arguments = arguments.into();
    let output = EXTENSION.run(&call, host)?;
    assert_eq!(output.live_http_requests, 0, "every request was dropped");
    Ok(output)
}

fn error(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> String {
    match run(function, arguments, host) {
        Ok(_) => panic!("{function} did not fail"),
        Err(error) => error.0,
    }
}

/// The values of a column as texts, `NULL` for NULL.
fn column(output: &Output, name: &str) -> Vec<String> {
    let values = |batch: RecordBatch| {
        let column = batch
            .column_by_name(name)
            .unwrap_or_else(|| panic!("a column {name}"))
            .clone();
        let value = move |row| match column.data_type() {
            _ if column.is_null(row) => "NULL".to_owned(),
            DataType::Int64 => column.as_primitive::<Int64Type>().value(row).to_string(),
            _ => column.as_string::<i32>().value(row).to_owned(),
        };
        (0..batch.num_rows()).map(value).collect::<Vec<_>>()
    };
    output.batches().unwrap().into_iter().flat_map(values).collect()
}

/// Runs a function whose requests go to the URL and are answered with the file, and compares some columns.
fn reads(function: &str, arguments: impl Into<Vec<Argument>>, url: &str, answer: &str, columns: &[(&str, &[&str])]) {
    let source = Source::new(|_, _| respond(200, file(answer)));
    let output = run(function, arguments, &source).unwrap();
    for request in source.requests.borrow().iter() {
        assert!(
            request.method == "GET" && request.url.starts_with(url),
            "{}",
            request.url
        );
        // The most that ArcGIS servers take is 2048
        assert!(request.url.len() < 1500, "{}", request.url);
    }
    for (name, values) in columns {
        assert_eq!(column(&output, name), *values, "{name}");
    }
}

#[test]
fn reads_usace_dams() {
    reads(
        "usace_dams",
        [bbox(&[-95.6, 29.6, -95.2, 29.9])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NID_v1/FeatureServer/0/query",
        "usace_dams.json",
        &[
            ("OBJECTID", &["77685", "82239"]),
            ("NIDID", &["TX01557", "TX06947"]),
            ("FEDERAL_ID", &["TX01557", "TX06947"]),
        ],
    );
}

#[test]
fn reads_usace_levees_boreholes() {
    reads(
        "usace_levees_boreholes",
        [bbox(&[-90.2, 29.9125, -90.0, 30.0375])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/0/query",
        "usace_levees_boreholes.json",
        &[
            ("OBJECTID", &["38706", "38707"]),
            (
                "SEGMENT_NAME",
                &[
                    "Orleans LD - New Orleans East Bank (Orleans Metro Subbasin)",
                    "East Jefferson LD - New Orleans East Bank",
                ],
            ),
            ("LEVEE_STATION_CODE", &["15+46.55", "446+24.18"]),
        ],
    );
}

#[test]
fn reads_usace_levees_levee_stations() {
    reads(
        "usace_levees_levee_stations",
        [bbox(&[-90.15, 29.94375, -90.05, 30.00625])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/1/query",
        "usace_levees_levee_stations.json",
        &[
            ("OBJECTID", &["411269", "411338"]),
            (
                "SEGMENT_NAME",
                &[
                    "Orleans LD - New Orleans East Bank (Orleans Metro Subbasin)",
                    "Algiers LD - New Orleans West Bank (West Side Algiers Canal)",
                ],
            ),
            ("SYSTEM_NAME", &["New Orleans East Bank", "New Orleans West Bank"]),
        ],
    );
}

#[test]
fn reads_usace_levees_piezometers() {
    reads(
        "usace_levees_piezometers",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/2/query",
        "usace_levees_piezometers.json",
        &[
            ("OBJECTID", &["2251", "2263"]),
            (
                "SEGMENT_NAME",
                &[
                    "Algiers LD - New Orleans West Bank (East Side Algiers Canal)",
                    "Plaquemines LD - Caernarvon to Phoenix Polder (Below Caernarvon Floodwall)",
                ],
            ),
            (
                "SYSTEM_NAME",
                &["New Orleans West Bank", "Caernarvon to Phoenix Polder"],
            ),
        ],
    );
}

#[test]
fn reads_usace_levees_pipe_gates() {
    reads(
        "usace_levees_pipe_gates",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/3/query",
        "usace_levees_pipe_gates.json",
        &[
            ("OBJECTID", &["8252", "8256"]),
            (
                "SEGMENT_NAME",
                &[
                    "Orleans LD - New Orleans East Bank (Orleans Metro Subbasin)",
                    "Orleans LD - New Orleans East Bank (Orleans Metro Subbasin)",
                ],
            ),
            ("SYSTEM_NAME", &["New Orleans East Bank", "New Orleans East Bank"]),
        ],
    );
}

#[test]
fn reads_usace_levees_pump_stations() {
    reads(
        "usace_levees_pump_stations",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/4/query",
        "usace_levees_pump_stations.json",
        &[
            ("OBJECTID", &["1858", "1860"]),
            (
                "SEGMENT_NAME",
                &[
                    "East Jefferson LD - New Orleans East Bank",
                    "Orleans LD - New Orleans East Bank (Orleans Metro Subbasin)",
                ],
            ),
            ("PUMPSTATION_NAME", &["Airline PS", "OP#19 PS"]),
        ],
    );
}

#[test]
fn reads_usace_levees_relief_wells() {
    reads(
        "usace_levees_relief_wells",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/5/query",
        "usace_levees_relief_wells.json",
        &[
            ("OBJECTID", &["8617", "8618"]),
            ("WELL_NAME", &["27AW", "31N2"]),
            ("CONSTRUCTION_YEAR", &["2006", "2011"]),
        ],
    );
}

#[test]
fn reads_usace_levees_crossings() {
    reads(
        "usace_levees_crossings",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/6/query",
        "usace_levees_crossings.json",
        &[
            ("OBJECTID", &["105641", "105645"]),
            (
                "SEGMENT_NAME",
                &[
                    "Algiers LD - New Orleans West Bank (West Side Algiers Canal)",
                    "West Jefferson LD - New Orleans West Bank",
                ],
            ),
            ("LEVEE_STATION_CODE", &["979+67.35", "11+06.40"]),
        ],
    );
}

#[test]
fn reads_usace_levees_alignment_lines() {
    reads(
        "usace_levees_alignment_lines",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/7/query",
        "usace_levees_alignment_lines.json",
        &[
            ("OBJECTID", &["19685", "19688"]),
            ("ALIGN_TYPE", &["closure", "floodwall"]),
            ("SEGMENT_NAME", &["West Return Segment", "West Return Segment"]),
        ],
    );
}

#[test]
fn reads_usace_levees_closure_structures() {
    reads(
        "usace_levees_closure_structures",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/8/query",
        "usace_levees_closure_structures.json",
        &[
            ("OBJECTID", &["1514", "2524"]),
            (
                "SEGMENT_NAME",
                &["West Return Segment", "Plaquemines LD - New Orleans West Bank"],
            ),
            ("SYSTEM_NAME", &["West Return Segment", "New Orleans West Bank"]),
        ],
    );
}

#[test]
fn reads_usace_levees_cross_sections() {
    reads(
        "usace_levees_cross_sections",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/9/query",
        "usace_levees_cross_sections.json",
        &[
            ("OBJECTID", &["34570", "58738"]),
            (
                "SEGMENT_NAME",
                &[
                    "MISSISSIPPI RIVER (Plaquemines-1 Left side)",
                    "Orleans LD - New Orleans East Bank (St Bernard Subbasin)",
                ],
            ),
            (
                "SYSTEM_NAME",
                &["MISSISSIPPI RIVER (Plaquemines-1 Left side)", "New Orleans East Bank"],
            ),
        ],
    );
}

#[test]
fn reads_usace_levees_embankments() {
    reads(
        "usace_levees_embankments",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/10/query",
        "usace_levees_embankments.json",
        &[
            ("OBJECTID", &["31", "18466"]),
            (
                "SEGMENT_NAME",
                &[
                    "Old Jackson Levee",
                    "Plaquemines LD - New Orleans West Bank (West Side Algiers Canal)",
                ],
            ),
            ("SYSTEM_NAME", &["Old Jackson Levee", "New Orleans West Bank"]),
        ],
    );
}

#[test]
fn reads_usace_levees_floodwalls() {
    reads(
        "usace_levees_floodwalls",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/11/query",
        "usace_levees_floodwalls.json",
        &[
            ("OBJECTID", &["9175", "9759"]),
            ("SEGMENT_NAME", &["West Return Segment", "West Return Segment"]),
            ("SYSTEM_NAME", &["West Return Segment", "West Return Segment"]),
        ],
    );
}

#[test]
fn reads_usace_levees_frm_lines() {
    reads(
        "usace_levees_frm_lines",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/12/query",
        "usace_levees_frm_lines.json",
        &[
            ("OBJECTID", &["1", "2"]),
            ("SEGMENT_NAME", &["Oil City, PA - Ice Boom", "Oil City, PA - Ice Dam"]),
            ("SYSTEM_NAME", &["Oil City, PA - Ice Boom", "Oil City, PA - Ice Dam"]),
        ],
    );
}

#[test]
fn reads_usace_levees_pipes() {
    reads(
        "usace_levees_pipes",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/13/query",
        "usace_levees_pipes.json",
        &[
            ("OBJECTID", &["7695", "7743"]),
            ("PIPE_ID", &["4416000060", "4416000061"]),
            ("LEVEE_STATION_CODE", &["326+83.80", "254+82.46"]),
        ],
    );
}

#[test]
fn reads_usace_levees_system_routes() {
    reads(
        "usace_levees_system_routes",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/14/query",
        "usace_levees_system_routes.json",
        &[
            ("OBJECTID", &["435", "712"]),
            (
                "SYSTEM_NAME",
                &[
                    "Lake Pontchartrain Segment",
                    "MISSISSIPPI RIVER (Plaquemines-1 Left side)",
                ],
            ),
            ("COUNTIES", &["Jefferson", "Plaquemines"]),
        ],
    );
}

#[test]
fn reads_usace_levees_toe_drains() {
    reads(
        "usace_levees_toe_drains",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/15/query",
        "usace_levees_toe_drains.json",
        &[
            ("OBJECTID", &["1", "2"]),
            (
                "SEGMENT_NAME",
                &["Midland - Columbia River Levee", "Midland - Columbia River Levee"],
            ),
            ("SYSTEM_NAME", &["Midland", "Midland"]),
        ],
    );
}

#[test]
fn reads_usace_levees_berms() {
    reads(
        "usace_levees_berms",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/16/query",
        "usace_levees_berms.json",
        &[
            ("OBJECTID", &["1", "2"]),
            ("BERM_ID", &["5144000003", "5144000155"]),
            ("FC_SEGMENT_ID", &["5104500060", "5104260001"]),
        ],
    );
}

#[test]
fn reads_usace_levees_leveed_areas() {
    reads(
        "usace_levees_leveed_areas",
        [bbox(&[-90.3, 29.85, -89.9, 30.1])],
        "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer/17/query",
        "usace_levees_leveed_areas.json",
        &[
            ("OBJECTID", &["648", "2013"]),
            (
                "SYSTEM_NAME",
                &["Donner Canal West Bank Sub System", "Old Jackson Levee"],
            ),
            ("COUNTIES", &["Jefferson, Orleans, Plaquemines", "St. Bernard"]),
        ],
    );
}

#[test]
fn reads_usace_locks() {
    reads(
        "usace_locks",
        [bbox(&[-92.0, 29.0, -88.0, 32.0])],
        "https://services7.arcgis.com/n1YM8pTrFmm7L4hs/ArcGIS/rest/services/Locks/FeatureServer/0/query",
        "usace_locks.json",
        &[
            ("OBJECTID", &["23", "24"]),
            ("ID", &["23", "24"]),
            ("NDCCODE", &["2086085601", "2086000101"]),
        ],
    );
}

#[test]
fn reads_usace_ports() {
    reads(
        "usace_ports",
        [bbox(&[-95.6, 29.6, -95.2, 29.9])],
        "https://services7.arcgis.com/n1YM8pTrFmm7L4hs/ArcGIS/rest/services/Principal_Ports/FeatureServer/0/query",
        "usace_ports.json",
        &[
            ("OBJECTID", &["99"]),
            ("TYPE", &["Coastal"]),
            ("PORTNAME", &["Houston Port Authority, TX"]),
        ],
    );
}

/// `count` features, and whether the server says that there are more.
fn features(count: u64, more: bool) -> String {
    let features = vec![r#"{"properties": {}}"#; count as usize].join(", ");
    format!(r#"{{"features": [{features}], "exceededTransferLimit": {more}}}"#)
}

fn offset(url: &str) -> u64 {
    url.rsplit_once("resultOffset=").unwrap().1.parse().unwrap()
}

#[test]
fn reads_pages_until_one_is_not_full() {
    let arguments = |size| {
        [
            bbox(&[0.0, 0.0, 1.0, 1.0]),
            Argument::Null,
            Argument::Null,
            Argument::Integer(size),
        ]
    };
    let source = Source::new(|request, _| match offset(&request.url) {
        // Behind the end, the server fails
        offset if offset > 250 => respond(400, "behind the end"),
        offset => respond(200, features((250 - offset).min(100), false)),
    });
    assert_eq!(
        run("usace_dams", arguments(100), &source).unwrap().row_count().unwrap(),
        250
    );
    let offsets: Vec<_> = source
        .requests
        .borrow()
        .iter()
        .map(|request| offset(&request.url))
        .collect();
    assert_eq!(offsets[..3], [0, 100, 200]);
    // The server returns fewer than it was asked for: 30 at a time
    let source = Source::new(|request, _| {
        let left = 100 - offset(&request.url).min(100);
        respond(200, features(left.min(30), left > 30))
    });
    assert_eq!(
        run("usace_dams", arguments(50), &source).unwrap().row_count().unwrap(),
        100
    );
}

#[test]
fn checks_arguments_without_requests() {
    let source = Source::new(|_, _| panic!("a request"));
    let message = error("usace_dams", [bbox(&[1.0, 2.0, 3.0])], &source);
    assert!(
        message.contains("bbox must be ARRAY[west, south, east, north]"),
        "{message}"
    );
    let size = error(
        "usace_dams",
        [
            bbox(&[0.0, 0.0, 1.0, 1.0]),
            Argument::Null,
            Argument::Null,
            Argument::Integer(0),
        ],
        &source,
    );
    assert!(size.contains("page_size must be at least 1"), "{size}");
}

#[test]
fn errors_with_the_status_200_fail() {
    let source = Source::new(|_, _| respond(200, r#"{"error": {"code": 400, "message": "Cannot perform query"}}"#));
    let message = error("usace_dams", [bbox(&[0.0, 0.0, 1.0, 1.0])], &source);
    assert!(message.contains("Cannot perform query"), "{message}");
}

#[test]
fn retries_when_the_server_fails() {
    let source = Source::new(|_, count| match count {
        0 | 1 => respond(503, "busy"),
        _ => respond(200, file("usace_dams.json")),
    });
    run("usace_dams", [bbox(&[-95.6, 29.6, -95.2, 29.9])], &source).unwrap();
    let source = Source::new(|_, _| respond(503, "busy"));
    let message = error("usace_dams", [bbox(&[-95.6, 29.6, -95.2, 29.9])], &source);
    assert!(message.contains("HTTP 503") && message.contains("busy"), "{message}");
    assert_eq!(source.requests.borrow().len(), 3);
    let source = Source::new(|_, _| respond(404, "gone"));
    assert!(error("usace_dams", [bbox(&[-95.6, 29.6, -95.2, 29.9])], &source).contains("HTTP 404"));
    assert_eq!(source.requests.borrow().len(), 1);
}
