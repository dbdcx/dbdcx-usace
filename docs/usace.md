# usace

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The dams, levee systems, locks and principal ports of the United States, from the Army Corps of Engineers.

It is a port of the functions for this source in the DuckDB extension [opendata](https://github.com/am2222/duckdb-opendata),
and keeps their names, arguments and columns.

| Function | |
| --- | --- |
| [`usace_dams`](#usace_dams) | Dams of the National Inventory of Dams |
| [`usace_levees_boreholes`](#usace_levees_boreholes) | Levees: boreholes |
| [`usace_levees_levee_stations`](#usace_levees_levee_stations) | Levees: levee stations |
| [`usace_levees_piezometers`](#usace_levees_piezometers) | Levees: piezometers |
| [`usace_levees_pipe_gates`](#usace_levees_pipe_gates) | Levees: pipe gates |
| [`usace_levees_pump_stations`](#usace_levees_pump_stations) | Levees: pump stations |
| [`usace_levees_relief_wells`](#usace_levees_relief_wells) | Levees: relief wells |
| [`usace_levees_crossings`](#usace_levees_crossings) | Levees: crossings |
| [`usace_levees_alignment_lines`](#usace_levees_alignment_lines) | Levees: alignment lines |
| [`usace_levees_closure_structures`](#usace_levees_closure_structures) | Levees: closure structures |
| [`usace_levees_cross_sections`](#usace_levees_cross_sections) | Levees: cross sections |
| [`usace_levees_embankments`](#usace_levees_embankments) | Levees: embankments |
| [`usace_levees_floodwalls`](#usace_levees_floodwalls) | Levees: floodwalls |
| [`usace_levees_frm_lines`](#usace_levees_frm_lines) | Levees: flood risk management lines |
| [`usace_levees_pipes`](#usace_levees_pipes) | Levees: pipes |
| [`usace_levees_system_routes`](#usace_levees_system_routes) | Levees: system routes |
| [`usace_levees_toe_drains`](#usace_levees_toe_drains) | Levees: toe drains |
| [`usace_levees_berms`](#usace_levees_berms) | Levees: berms |
| [`usace_levees_leveed_areas`](#usace_levees_leveed_areas) | Levees: leveed areas |
| [`usace_locks`](#usace_locks) | Navigation locks |
| [`usace_ports`](#usace_ports) | Principal ports |

An argument that is left out or NULL has its default. Some names are words of SQL and need quotes, e.g. `"where" => …`.

Geometries are WKT. SQL casts them: `geometry::geography`.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origins `https://services2.arcgis.com` and `https://services7.arcgis.com`. In a browser the source also has to allow requests from other origins (CORS).

## Functions

### usace_dams

`usace_dams(bbox, where => …, max_allowable_offset => …, page_size => …)`: Dams of the National Inventory of Dams.

```sql
SELECT * FROM usace_dams(ARRAY[-95.6, 29.6, -95.2, 29.9]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | The ObjectID is a system-generated unique identifier for each record in an ArcGIS Online feature layer or table. It ensures that every feature has a distinct reference, which is essential for editing, querying, and managing data. |
| `NIDID` | varchar | The official National Inventory of Dams ID (NID ID) identification number for the dam. The first two characters of the identity are the two-letter state abbreviation, based on the location of the dam. The last five to six characters of the identity are a unique number (AB#####) |
| `OTHER_STRUCTURE_ID` | varchar | The identification number (S001, S002, etc.) of a separate structure, such as a saddle dam or dike, associated with the dam project. This field applies only to saddle dams, dikes or other separate structures associated with a primary dam. This field is blank for all other dams |
| `FEDERAL_ID` | varchar | The unique identifier for each dam record. For saddle dams, dikes or other separate structures associated with the dam project, it is a concatenation of the primary dam’s NID ID and the Other Structure ID. For all other dams, it is the NID ID. |
| `DATA_UPDATED` | timestamp with time zone | Date data was submitted to the US Army Corps of Engineers for inclusion to the NID or date the regulatory agency updated the online NID database |
| `NAME` | varchar | The official name of the dam. No abbreviations unless the abbreviation is a part of the official name. For dams that do not have an official name, the popular name is used |
| `OTHER_NAMES` | varchar | Names other than the official name (i.e., reservoir name) of the dam in common use. Multiple names are separated by a semi-colon. Blank if not applicable |
| `OWNER_TYPES` | varchar | Category describing the dam owner(s) |
| `PRIMARY_OWNER_TYPE` | varchar | Category describing the owner type. If more than one owner type, the main owner type is used |
| `STATE_FED_AGENCY` | varchar | The State or Agency identification number for the dam (if applicable) |
| `NUMBER_ASSOCIATED_STRUCTURES` | bigint | Number of separate structures associated with this dam project. Includes saddle dams (or dikes) as defined in FEMA 148: Federal Guidelines for Dam Safety, Glossary of Terms, as a subsidiary dam of any type constructed across a saddle or low point on the perimeter of a reservoir |
| `DESIGNER_NAMES` | varchar | Principal firm(s) or agency accomplishing design of dam and major appurtenant operating features, and major modifications. |
| `NON_FED_ON_FED` | varchar | Indicates whether this dam is a non-federal dam located on federal property |
| `STATE_REGULATED` | varchar | Indicates if dam is state regulated, based on State Permitting Authority, State Inspection Authority and State Enforcement Authority |
| `STATE_JURISDICTION` | varchar | Indicates if this dam meets the state regulatory organization’s definition of a jurisdictional dam |
| `STATE_REGULATORY_AGENCY` | varchar | Name of the primary state agency with regulatory or approval authority over the dam |
| `STATE_PERMITTING` | varchar | Indicates if the state regulatory organization has the authority to review and approve plans and specifications to construct, enlarge, remove, and abandon dams (from the National Dam Safety Program |
| `STATE_INSPECTION` | varchar | Indicates if the state regulatory organization has the authority to require or perform the inspection, at least once every five years, of all dams and reservoirs that would pose a significant threat to human life and property in case of failure to determine the continued safety of the dams and rese… |
| `STATE_ENFORCEMENT` | varchar | Indicates if the state regulatory organization has the authority to issue notices, when applicable, to require owners of dams to perform necessary maintenance or remedial work, revise operating procedures, or take other actions, including breaching dams when necessary (from the National Dam Safety… |
| `PRIMARY_SOURCE_AGENCY` | varchar | Primary state or federal agency responsible for providing and updating the (National Inventory of Dams (NID) data |
| `LATITUDE` | double | The north–south geographic coordinates |
| `LONGITUDE` | double | The east–west geographic coordinates |
| `STATE` | varchar | State or territory where dam is located |
| `COUNTYSTATE` | varchar | County and state of the dam site for administrative reference. This helps align the record to local emergency management and planning. It also supports GIS joins with county datasets. |
| `CITY` | varchar | Nearest city or town associated with the dam’s location. Used for public communication and situational awareness. Helps non‑technical users identify the general area. |
| `DISTANCE` | double | Distance from the dam to the nearest affected downstream city/town/village (listed in the Nearest Downstream City/Town), to the nearest mile (and tenth if appropriate). |
| `RIVER_OR_STREAM` | varchar | The River or Stream designation may be entered in one of two ways. For the convenience of some organizations, an alternative field entry is provided which is consistent with the “tributary and offstream” designations used in the 1995-96 NID. |
| `CONGDIST` | varchar | Congressional District where dam is located |
| `CONG_REPRESNTATIVE` | varchar | Name of the U.S. Representative for the listed congressional district. Included to support public communication and outreach. May change with redistricting and election cycles. |
| `FED_AGENCY_OWNERS` | varchar | Federal agency that owns the dam (or a component of the dam). If multiple agencies are involved in owning the dam, agencies are separated by semi-colon |
| `FED_AGENCY_FUNDINGS` | varchar | Federal agency that was involved in funding of the dam. If multiple agencies were/are involved with the funding, agencies are separated by semi-colon |
| `FED_AGENCY_DESIGNERS` | varchar | Federal agency that was involved in the design of the dam. If multiple agencies were/are involved with the design, agencies are separated by semi-colon |
| `FED_AGENCY_CONSTRUCTIONS` | varchar | Federal agency that was involved in the construction of the dam. If multiple agencies were/are involved with the construction, agencies are separated by semi-colon |
| `FED_AGENCY_REGULATORIES` | varchar | Federal agency that is involved in the regulation of the dam. If multiple agencies are involved in regulating the dam, agencies are separated by semi-colon |
| `FED_AGENCY_INSPECTIONS` | varchar | Federal agency that is involved in the inspection of the dam. If multiple agencies are involved in inspecting the dam, agencies are separated by semi-colon |
| `FED_AGENCY_OPERATIONS` | varchar | Federal agency that is involved in the operation of the dam. If multiple agencies are involved in operating the dam, agencies are separated by semi-colon |
| `FED_AGENCY_OTHERS` | varchar | Federal agency that was/is involved in other aspects of the dam. If multiple agencies are involved in other aspects, agencies are separated by semi-colon |
| `PRIMARY_PURPOSE` | varchar | Category describing the main purpose for which the reservoir is used. If more than one purpose, the most important is used |
| `PURPOSES` | varchar | Category describing the current purpose(s) for which the reservoir is used |
| `PRIMARY_DAM_TYPE` | varchar | Category describing the main type of dam. If more than one type, the most dominant is used |
| `DAM_TYPES` | varchar | Category describing the type of dam |
| `CORE_TYPES` | varchar | Indicates the position, type of watertight member and certainty |
| `FOUNDATIONS` | varchar | The material upon which dam is founded |
| `DAM_HEIGHT` | double | Height of the dam, in feet to the nearest foot. The vertical distance between the lowest point on the crest of the dam and the lowest point in the original streambed |
| `HYDRAULIC_HEIGHT` | double | Hydraulic height of the dam, in feet to the nearest foot, which is defined as the vertical difference between the maximum design water level and the lowest point in the original streambed |
| `STRUCTURAL_HEIGHT` | double | Structural height of the dam, which is defined as the vertical distance from the lowest point of the excavated foundation to the top of the dam. Top of dam refers to the parapet wall and not the crest |
| `NID_HEIGHT` | bigint | Maximum value of dam height, structural height, and hydraulic height. Accepted as the general height of the dam |
| `DAM_LENGTH` | double | Length of the dam, in feet. T is defined as the length along the top of the dam. This also includes the spillway, powerplant, navigation lock, fish pass, etc., where these form part of the length of the dam. If detached from the dam, these structures should not be included. |
| `DAM_VOLUME` | bigint | Total number of cubic yards occupied by the materials used in the dam structure. Portions of powerhouse, locks, and spillways are included only if they are an integral part of the dam and required for structural stability |
| `YEAR_COMPLETED` | bigint | Year (four digits) when the original main dam structure was completed. If unknown, and reasonable estimate is unavailable, the value will be blank |
| `NID_STORAGE` | double | Maximum value of normal storage and maximum storage. Accepted as the general storage of the dam |
| `MAX_STORAGE` | double | Maximum storage, in acre-feet, which is defined as the total storage space in a reservoir below the maximum attainable water surface elevation, including any surcharge storage |
| `NORMAL_STORAGE` | double | Normal storage, in acre-feet, which is defined as the total storage space in a reservoir below the normal retention level, including dead and inactive storage and excluding any flood control or surcharge storage. For normally dry dams, the normal storage will be a zero value. If unknown, the value… |
| `SURFACE_AREA` | double | Surface area of the impoundment at its normal retention level |
| `DRAINAGE_AREA` | double | Drainage area of the dam, in square miles, which is defined as the area that drains to a particular point (in this case, the dam) on a river or stream |
| `MAX_DISCHARGE` | double | Number of cubic feet per second which the spillway is capable of discharging when the reservoir is at its maximum designed water surface elevation |
| `SPILLWAY_TYPE` | varchar | Category describing the type of spillway |
| `SPILLWAY_WIDTH` | bigint | The width of the spillway available for discharge when the reservoir is at its maximum designed water surface elevation |
| `NUMBER_OF_LOCKS` | bigint | Number of existing navigation locks for the project |
| `LENGTH_OF_LOCKS` | double | Length of the primary navigation lock to the nearest foot |
| `WIDTH_OF_LOCKS` | double | Width of the primary navigation lock |
| `YEARS_MODIFIED` | varchar | Year (four digits) when major modifications or rehabilitation of dam or major control structures were completed. Major modifications are defined as a structural, foundation, or mechanical construction activity which significantly restores the project to original condition; changes the project’s ope… |
| `OUTLET_GATES` | varchar | Category describing the type of (1) spillway and (2) controlled outlet gates, if any |
| `ASSOCIATED_STRUCTURES` | varchar | Number of separate structures associated with this dam project |
| `LAST_INSPECTION_DATE` | timestamp with time zone | Date of the most recent periodic or comprehensive inspection of the dam prior to the National Inventory of Dams (NID) data transmittal by the submitting agency |
| `INSPECTION_FREQUENCY` | bigint | The scheduled frequency interval for periodic or comprehensive inspections, in years |
| `HAZARD_POTENTIAL` | varchar | Category to indicate the potential hazard to the downstream area resulting from failure or mis-operation of the dam or facilities. It reflects probable loss of human life and impacts on economic, environmental, and lifeline interests. The hazard potential does not speak to the condition of the dam… |
| `CONDITION_ASSESSMENT` | varchar | Assessment that best describes the condition of the dam based on available information |
| `CONDITION_ASSESS_DATE` | timestamp with time zone | Date of the most recent assessment of the dam prior to the NID data transmittal by the submitting agency |
| `EAP_PREPARED` | varchar | Indicates whether this dam has an Emergency Action Plan (EAP) developed by the dam owner. An EAP is defined as a plan of action to be taken to reduce the potential for property damage and loss of life in an area affected by a dam failure or large flood |
| `EAP_LAST_REV_DATE` | timestamp with time zone | Indicates whether this dam has an Emergency Action Plan (EAP) developed by the dam owner. An EAP is defined as a plan of action to be taken to reduce the potential for property damage and loss of life in an area affected by a dam failure or large flood |
| `FORMER_NAMES` | varchar | Previous reservoir or dam name(s), if changed. Multiple names are separated by a semi-colon |
| `IS_ASSOCIATED_STRUCTURE` | varchar | Calculated field: Listed as Yes if there is an Other Structure ID to indicate the dam is a separate/associated structure to a primary dam. |
| `AIANNH` | varchar | Name of federally recognized American Indian reservations and off-reservation trust land areas, state-recognized American Indian reservations, or Hawaiian home lands (HHLs). |
| `FEDERALLY_REGULATED_DAM` | varchar | Calculated field: based on the data field “Federal Agency Involvement Regulatory”. If a Federal Agency is listed as being involved in the regulatory aspects of the dam, then the dam is listed as Yes, federally regulated. |
| `BUILT_UNDER_SEC_OF_AG_AUTH` | varchar | Indicating whether this dam was designed and built by the Natural Resources Conservation Service (NRCS) through one of the four Watershed Program authorizations. |
| `NRCS_WATERSHED_DAM_AUTH` | varchar | If this dam was designed and built by the Natural Resources Conservation Service (NRCS) through one of the four Watershed Program authorizations, the specific authorization is listed. |
| `OPERATIONAL_STATUS` | varchar | Category that best describes the operational or remediation activities of the dam based on available information. |
| `OPERATIONAL_STATUS_DATE` | timestamp with time zone | Date of the most recent operational status assessment of the dam prior to the NID data transmittal by the submitting agency. |
| `WEBSITE_URL` | varchar | Web Site for more information on specific dam or regulatory agency. |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### usace_levees_boreholes

`usace_levees_boreholes(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: boreholes.

```sql
SELECT * FROM usace_levees_boreholes(ARRAY[-90.2, 29.9125, -90.0, 30.0375]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `BOREHOLE_ID` | double | Unique id of the borehole. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `LEVEE_STATION_CODE` | varchar | Stationing in feet along the levee from its designated starting point, written like 120+00. |
| `START_DATE` | timestamp with time zone | Date drilling of the borehole started. |
| `COMPLETION_DATE` | timestamp with time zone | Date drilling of the borehole was completed. |
| `REFERENCE_PT_ELEVATION` | double | Elevation of the borehole's reference point (NLD convention: feet, NAVD 88). |
| `REFERENCE_PT_DESCRIPTION` | varchar | Description of the borehole's reference point. |
| `GROUND_SURF_ELEVATION` | double | Ground surface elevation at the borehole (NLD convention: feet, NAVD 88). |
| `TOTAL_DEPTH` | double | The total depth in feet of the borehole or boring, measured from the ground surface to the bottom of the borehole or boring |
| `FEATURE_DESC` | varchar | A description of the boring that includes a local identifier in filing system |
| `SURVEY_DATE` | timestamp with time zone | Date of the survey. |
| `DATA_SOURCE` | varchar | Method used to capture the feature: Digitized off of quad sheets, Surveyed using RTK GPS, Surveyed using Total Station, Surveyed using mapping grade GPS, LIDAR, Heads-up digitizing, Design Coordinates, Other, … |
| `TYPE` | varchar | A general classification field used to describe the type of feature, structure, or data element. |
| `BORING_METHOD` | varchar | Boring method: Auger Boring, Core Boring, Core Boring with SPT, Cone Penetration Test Probe, Hand Auger, Power Auger, Wash Boring, Test Pit, … |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### usace_levees_levee_stations

`usace_levees_levee_stations(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: levee stations.

```sql
SELECT * FROM usace_levees_levee_stations(ARRAY[-90.15, 29.94375, -90.05, 30.00625]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `LEVEE_STATION_ID` | double | Unique id of the levee station point. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `LEVEE_STATION_CODE` | varchar | Stationing in feet along the levee from its designated starting point, written like 120+00. |
| `STATION_ELEVATION` | double | Elevation at the station, in feet. |
| `CAPTURE_STATION_ELEVATION` | varchar | The elevation (in feet or meters) of the location where data was collected or measured, such as a survey station or monitoring point along the levee system |
| `DATA_SOURCE` | varchar | Method used to capture the feature: Digitized off of quad sheets, Surveyed using RTK GPS, Surveyed using Total Station, Surveyed using mapping grade GPS, LIDAR, Heads-up digitizing, Design Coordinates, Other, … |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### usace_levees_piezometers

`usace_levees_piezometers(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: piezometers.

```sql
SELECT * FROM usace_levees_piezometers(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `PIEZOM_NAME` | varchar | Name, designation or alias of the piezometer tube. |
| `PIEZOM_ID` | double | Unique id of the piezometer. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `LEVEE_STATION_CODE` | varchar | Stationing in feet along the levee from its designated starting point, written like 120+00. |
| `TOP_ELEVATION_FEET` | double | Elevation at the top of the piezometer tube, in feet. |
| `TUBE_TIP_ELEVATION_FEET` | double | Elevation at the tip (bottom) of the piezometer tube, in feet. |
| `SURVEY_DATE` | timestamp with time zone | Date of the survey. |
| `DATA_SOURCE` | varchar | Method used to capture the feature: Digitized off of quad sheets, Surveyed using RTK GPS, Surveyed using Total Station, Surveyed using mapping grade GPS, LIDAR, Heads-up digitizing, Design Coordinates, Other, … |
| `LOCATION_OFFSET` | double | Offset of the piezometer from the levee center, in feet. |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### usace_levees_pipe_gates

`usace_levees_pipe_gates(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: pipe gates.

```sql
SELECT * FROM usace_levees_pipe_gates(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `GATE_ID` | double | Unique id of the pipe gate. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `PIPE_ID` | double | Id of the pipe (Pipes layer) the gate is attached to. |
| `LEVEE_STATION_CODE` | varchar | Stationing in feet along the levee from its designated starting point, written like 120+00. |
| `GATE_TYPE` | varchar | Type of gate: Flap Gate, Sluice Gate, Flap Gate and Sluice Gate, Gate Wells, Other. |
| `SURVEY_DATE` | timestamp with time zone | Date of the survey. |
| `DATA_SOURCE` | varchar | Method used to capture the feature: Digitized off of quad sheets, Surveyed using RTK GPS, Surveyed using Total Station, Surveyed using mapping grade GPS, LIDAR, Heads-up digitizing, Design Coordinates, Other, … |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### usace_levees_pump_stations

`usace_levees_pump_stations(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: pump stations.

```sql
SELECT * FROM usace_levees_pump_stations(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `PUMPSTATION_NAME` | varchar | Name of the pump station used to remove water from the interior of the levee. |
| `PUMPSTATION_ID` | double | Unique identifier for a pump station associated with the levee system. |
| `NUMBER_PUMPS` | double | Number of pumps in the station. |
| `CONSTRUCTION_YEAR` | bigint | Year the pump station was completed or first opened. |
| `PUMP_CAPACITY` | double | Combined pumping capacity of all pumps at the maximum design head, in gallons per minute (GPM). |
| `BACKUP_POWER` | varchar | For electric-motor-driven pumps, whether there is a backup generator: Yes or No. |
| `SURVEY_DATE` | timestamp with time zone | Date of the survey. |
| `DATA_SOURCE` | varchar | Method used to capture the feature: Digitized off of quad sheets, Surveyed using RTK GPS, Surveyed using Total Station, Surveyed using mapping grade GPS, LIDAR, Heads-up digitizing, Design Coordinates, Other, … |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### usace_levees_relief_wells

`usace_levees_relief_wells(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: relief wells.

```sql
SELECT * FROM usace_levees_relief_wells(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `WELL_NAME` | varchar | Commonly used name or alias of the relief well. |
| `RELIEF_WELL_ID` | double | Unique id of the relief well. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `CONSTRUCTION_YEAR` | bigint | Year construction was completed. |
| `WELL_DEPTH_FEET` | double | Depth of the relief well from the top of the casing, in feet. |
| `TOP_ELEVATION_FEET` | double | Elevation at the top of the well, in feet. |
| `WELL_DIAMETER_INCHES` | double | Design diameter of the well, in inches. |
| `SURVEY_DATE` | timestamp with time zone | Date of the survey. |
| `DATA_SOURCE` | varchar | Method used to capture the feature: Digitized off of quad sheets, Surveyed using RTK GPS, Surveyed using Total Station, Surveyed using mapping grade GPS, LIDAR, Heads-up digitizing, Design Coordinates, Other, … |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### usace_levees_crossings

`usace_levees_crossings(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: crossings.

```sql
SELECT * FROM usace_levees_crossings(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `CROSSING_ID` | double | Unique id of the crossing. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `LEVEE_STATION_CODE` | varchar | Stationing in feet along the levee from its designated starting point, written like 120+00. |
| `DATE_BUILT` | timestamp with time zone | Date the crossing was first installed. |
| `WIDTH` | double | Width or diameter of the crossing, in feet. |
| `CLEARANCE` | double | Estimated vertical distance from the top of protection to the crossing, in feet. |
| `PERMITTED_IND` | double | Whether there is a permit for the crossing: 1 = Yes, 0 = No. |
| `PERMIT_DATE` | timestamp with time zone | Date of the permit. |
| `PERMIT_NUM` | varchar | Permit number. |
| `CROSSING_TYPE` | varchar | Crossing type: Road, Railroad, Pipeline, Utility, Other. |
| `CROSSING_PATH` | varchar | How the crossing passes the levee: Above, Below, Over, Through. |
| `SURVEY_DATE` | timestamp with time zone | Date of the survey. |
| `DATA_SOURCE` | varchar | Method used to capture the feature: Digitized off of quad sheets, Surveyed using RTK GPS, Surveyed using Total Station, Surveyed using mapping grade GPS, LIDAR, Heads-up digitizing, Design Coordinates, Other, … |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### usace_levees_alignment_lines

`usace_levees_alignment_lines(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: alignment lines.

```sql
SELECT * FROM usace_levees_alignment_lines(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `ALIGN_ID` | double | Unique id of the alignment line. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `ALIGN_TYPE` | varchar | Type of feature making up the levee system alignment: levee, floodwall, high ground, road, railroad, bridge, closure, crossing, gravity drain, pump station, … |
| `NONPROJFEATURE` | varchar | Yes/No flag: whether the segment is a non-project feature of the system. |
| `SYSTEM_TYPE` | varchar | Kind of system: Levee System, Dam-related System, Canal-related System, Channel, In-ground Canal, Elevated Canal, Coastal FRM System, FEMA Only, Under Review. |
| `STATES` | varchar | States the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COUNTIES` | varchar | Counties the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COMMUNITY_NAMES` | varchar | Communities (counties, cities, villages) the feature intersects, computed by the NLD; comma-separated names. |
| `DIVISIONS` | varchar | USACE division(s) the feature falls in, e.g. South Atlantic Division; computed by the NLD. |
| `DISTRICTS` | varchar | USACE district(s) the feature falls in, e.g. Jacksonville; computed by the NLD. |
| `FEMA_REGION_NAMES` | varchar | FEMA region number(s) the feature falls in, e.g. 4; computed by the NLD. |
| `CONGRESSIONAL_DISTRICTS` | varchar | Congressional district number(s) the feature intersects, comma-separated; computed by the NLD. |
| `AIANNH_NAMES` | varchar | American Indian, Alaska Native and Native Hawaiian areas the feature intersects; computed by the NLD. |
| `SPONSORS` | varchar | Organizations (sponsors, owners, operators, inspectors) linked to the levee system, semicolon-separated. |
| `SPONSOR_ROLE` | varchar | Role of each organization in SPONSORS, semicolon-separated in the same order: Owner / sponsor, Maintainer & operator, Owner, maintainer & operator, Inspection, Related Levee Issues Agency. |
| `SPONSOR_TYPE` | varchar | Type of each organization in SPONSORS, semicolon-separated: County Government, Municipal Government, State Government, Federal Government, Flood Control Agency, Public Utility, Private, Highway, … |
| `SYSTEM_IS_USACE` | varchar | Yes when the levee system is a USACE system; empty otherwise. |
| `SEGMENT_IS_USACE` | varchar | Yes when the levee segment is a USACE segment; empty otherwise. |
| `FLOOD_SOURCES` | varchar | Name(s) of the waterbody the levee protects against (e.g. Arkansas River, Lake Pontchartrain), comma-separated. |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `MRT_PROJECT` | varchar | Indicates association with the Mississippi River and Tributaries project. |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolyline, EPSG:4326 |

### usace_levees_closure_structures

`usace_levees_closure_structures(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: closure structures.

```sql
SELECT * FROM usace_levees_closure_structures(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `CLOSURE_ID` | double | Unique id of the closure structure. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `CLOSURE_NAME` | varchar | Commonly used name or alias of the closure. |
| `HEIGHT_FEET` | double | Height of the closure structure, in feet. |
| `WIDTH_FEET` | double | Overall width of the closure, in feet. |
| `CLOSURE_USE` | varchar | What the closed opening is used for: Road, Railroad, Pedestrian, Bike, Trail, Other. |
| `CLOSURE_TYPE` | varchar | Type of closure: Swing Single, Swing Double, Miter Hinge, Roll 2 Wheel, Stoplog, Sandbag, Removable Panel, Sector Gate, Vertical Lift, … |
| `SURVEY_DATE` | timestamp with time zone | Date of the survey. |
| `DATA_SOURCE` | varchar | Method used to capture the feature: Digitized off of quad sheets, Surveyed using RTK GPS, Surveyed using Total Station, Surveyed using mapping grade GPS, LIDAR, Heads-up digitizing, Design Coordinates, Other, … |
| `GAGE_CODE` | varchar | Identification number of the controlling river gage; should match the USACE CWMS water management database. |
| `GAGE_OWNER` | varchar | Name of the owner of the controlling gage. |
| `STATES` | varchar | States the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COUNTIES` | varchar | Counties the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COMMUNITY_NAMES` | varchar | Communities (counties, cities, villages) the feature intersects, computed by the NLD; comma-separated names. |
| `DIVISIONS` | varchar | USACE division(s) the feature falls in, e.g. South Atlantic Division; computed by the NLD. |
| `DISTRICTS` | varchar | USACE district(s) the feature falls in, e.g. Jacksonville; computed by the NLD. |
| `FEMA_REGION_NAMES` | varchar | FEMA region number(s) the feature falls in, e.g. 4; computed by the NLD. |
| `CONGRESSIONAL_DISTRICTS` | varchar | Congressional district number(s) the feature intersects, comma-separated; computed by the NLD. |
| `AIANNH_NAMES` | varchar | American Indian, Alaska Native and Native Hawaiian areas the feature intersects; computed by the NLD. |
| `SPONSORS` | varchar | Organizations (sponsors, owners, operators, inspectors) linked to the levee system, semicolon-separated. |
| `SPONSOR_ROLE` | varchar | Role of each organization in SPONSORS, semicolon-separated in the same order: Owner / sponsor, Maintainer & operator, Owner, maintainer & operator, Inspection, Related Levee Issues Agency. |
| `SPONSOR_TYPE` | varchar | Type of each organization in SPONSORS, semicolon-separated: County Government, Municipal Government, State Government, Federal Government, Flood Control Agency, Public Utility, Private, Highway, … |
| `FLOOD_SOURCES` | varchar | Name(s) of the waterbody the levee protects against (e.g. Arkansas River, Lake Pontchartrain), comma-separated. |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolyline, EPSG:4326 |

### usace_levees_cross_sections

`usace_levees_cross_sections(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: cross sections.

```sql
SELECT * FROM usace_levees_cross_sections(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `CROSS_SEC_ID` | double | Unique id of the cross section (a line perpendicular to the levee detailing elevations along it). NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `DATA_SOURCE` | varchar | Method used to capture the feature: Digitized off of quad sheets, Surveyed using RTK GPS, Surveyed using Total Station, Surveyed using mapping grade GPS, LIDAR, Heads-up digitizing, Design Coordinates, Other, … |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolyline, EPSG:4326 |

### usace_levees_embankments

`usace_levees_embankments(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: embankments.

```sql
SELECT * FROM usace_levees_embankments(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `EMBANK_ID` | double | Unique id of the embankment. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SLOPE_LANDSIDE` | varchar | Landside slope ratio of the levee, e.g. 3:1. |
| `SLOPE_WATERSIDE` | varchar | Waterside slope ratio of the levee, e.g. 3:1. |
| `PRIMARY_MATERIAL` | varchar | Primary material used to build the levee: Earthen, Clay, Sand, Concrete, Cinderblock, Sheet Metal, Wood, Logs, … |
| `SURVEY_DATE` | timestamp with time zone | Date of the survey. |
| `DATA_SOURCE` | varchar | Method used to capture the feature: Digitized off of quad sheets, Surveyed using RTK GPS, Surveyed using Total Station, Surveyed using mapping grade GPS, LIDAR, Heads-up digitizing, Design Coordinates, Other, … |
| `GAGE_CODE` | varchar | Identification number of the controlling river gage; should match the USACE CWMS water management database. |
| `GAGE_OWNER` | varchar | Name of the owner of the controlling gage. |
| `STATES` | varchar | States the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COUNTIES` | varchar | Counties the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COMMUNITY_NAMES` | varchar | Communities (counties, cities, villages) the feature intersects, computed by the NLD; comma-separated names. |
| `DIVISIONS` | varchar | USACE division(s) the feature falls in, e.g. South Atlantic Division; computed by the NLD. |
| `DISTRICTS` | varchar | USACE district(s) the feature falls in, e.g. Jacksonville; computed by the NLD. |
| `FEMA_REGION_NAMES` | varchar | FEMA region number(s) the feature falls in, e.g. 4; computed by the NLD. |
| `CONGRESSIONAL_DISTRICTS` | varchar | Congressional district number(s) the feature intersects, comma-separated; computed by the NLD. |
| `AIANNH_NAMES` | varchar | American Indian, Alaska Native and Native Hawaiian areas the feature intersects; computed by the NLD. |
| `SPONSORS` | varchar | Organizations (sponsors, owners, operators, inspectors) linked to the levee system, semicolon-separated. |
| `SPONSOR_ROLE` | varchar | Role of each organization in SPONSORS, semicolon-separated in the same order: Owner / sponsor, Maintainer & operator, Owner, maintainer & operator, Inspection, Related Levee Issues Agency. |
| `SPONSOR_TYPE` | varchar | Type of each organization in SPONSORS, semicolon-separated: County Government, Municipal Government, State Government, Federal Government, Flood Control Agency, Public Utility, Private, Highway, … |
| `FLOOD_SOURCES` | varchar | Name(s) of the waterbody the levee protects against (e.g. Arkansas River, Lake Pontchartrain), comma-separated. |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolyline, EPSG:4326 |

### usace_levees_floodwalls

`usace_levees_floodwalls(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: floodwalls.

```sql
SELECT * FROM usace_levees_floodwalls(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `FLOODWALL_ID` | double | Unique id of the floodwall. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `WALL_HEIGHT_FEET` | double | Height of the wall structure measured in feet. |
| `WALL_DEPTH_FEET` | double | Depth of the wall structure measured in feet. |
| `WALL_WIDTH_FEET` | double | Width of the wall structure measured in feet. |
| `WALLTYPE` | varchar | Type of floodwall: I-Wall, T-Wall, L-Wall, Other. |
| `PRIMARY_MATERIAL` | varchar | Primary material used to build the floodwall: Concrete, Sheet Metal, Brick, Cinderblock, Aluminum, Earthen, Wood, … |
| `SURVEY_DATE` | timestamp with time zone | Date of the survey. |
| `DATA_SOURCE` | varchar | Method used to capture the feature: Digitized off of quad sheets, Surveyed using RTK GPS, Surveyed using Total Station, Surveyed using mapping grade GPS, LIDAR, Heads-up digitizing, Design Coordinates, Other, … |
| `GAGE_CODE` | varchar | Identification number of the controlling river gage; should match the USACE CWMS water management database. |
| `GAGE_OWNER` | varchar | Name of the owner of the controlling gage. |
| `STATES` | varchar | States the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COUNTIES` | varchar | Counties the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COMMUNITY_NAMES` | varchar | Communities (counties, cities, villages) the feature intersects, computed by the NLD; comma-separated names. |
| `DIVISIONS` | varchar | USACE division(s) the feature falls in, e.g. South Atlantic Division; computed by the NLD. |
| `DISTRICTS` | varchar | USACE district(s) the feature falls in, e.g. Jacksonville; computed by the NLD. |
| `FEMA_REGION_NAMES` | varchar | FEMA region number(s) the feature falls in, e.g. 4; computed by the NLD. |
| `CONGRESSIONAL_DISTRICTS` | varchar | Congressional district number(s) the feature intersects, comma-separated; computed by the NLD. |
| `AIANNH_NAMES` | varchar | American Indian, Alaska Native and Native Hawaiian areas the feature intersects; computed by the NLD. |
| `SPONSORS` | varchar | Organizations (sponsors, owners, operators, inspectors) linked to the levee system, semicolon-separated. |
| `SPONSOR_ROLE` | varchar | Role of each organization in SPONSORS, semicolon-separated in the same order: Owner / sponsor, Maintainer & operator, Owner, maintainer & operator, Inspection, Related Levee Issues Agency. |
| `SPONSOR_TYPE` | varchar | Type of each organization in SPONSORS, semicolon-separated: County Government, Municipal Government, State Government, Federal Government, Flood Control Agency, Public Utility, Private, Highway, … |
| `FLOOD_SOURCES` | varchar | Name(s) of the waterbody the levee protects against (e.g. Arkansas River, Lake Pontchartrain), comma-separated. |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolyline, EPSG:4326 |

### usace_levees_frm_lines

`usace_levees_frm_lines(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: flood risk management lines.

```sql
SELECT * FROM usace_levees_frm_lines(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `FRM_ID` | double | Unique id of the flood risk management line. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `STRUCTURE_TYPE` | varchar | Type of feature making up the flood risk management alignment: Canal Elevated, Canal in Ground, Channel, Dam, Rip Rap, Wave Barrier, Weir, Coastal, Other. |
| `STATES` | varchar | States the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COUNTIES` | varchar | Counties the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COMMUNITY_NAMES` | varchar | Communities (counties, cities, villages) the feature intersects, computed by the NLD; comma-separated names. |
| `DIVISIONS` | varchar | USACE division(s) the feature falls in, e.g. South Atlantic Division; computed by the NLD. |
| `DISTRICTS` | varchar | USACE district(s) the feature falls in, e.g. Jacksonville; computed by the NLD. |
| `FEMA_REGION_NAMES` | varchar | FEMA region number(s) the feature falls in, e.g. 4; computed by the NLD. |
| `CONGRESSIONAL_DISTRICTS` | varchar | Congressional district number(s) the feature intersects, comma-separated; computed by the NLD. |
| `AIANNH_NAMES` | varchar | American Indian, Alaska Native and Native Hawaiian areas the feature intersects; computed by the NLD. |
| `SPONSORS` | varchar | Organizations (sponsors, owners, operators, inspectors) linked to the levee system, semicolon-separated. |
| `SPONSOR_ROLE` | varchar | Role of each organization in SPONSORS, semicolon-separated in the same order: Owner / sponsor, Maintainer & operator, Owner, maintainer & operator, Inspection, Related Levee Issues Agency. |
| `SPONSOR_TYPE` | varchar | Type of each organization in SPONSORS, semicolon-separated: County Government, Municipal Government, State Government, Federal Government, Flood Control Agency, Public Utility, Private, Highway, … |
| `FLOOD_SOURCES` | varchar | Name(s) of the waterbody the levee protects against (e.g. Arkansas River, Lake Pontchartrain), comma-separated. |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolyline, EPSG:4326 |

### usace_levees_pipes

`usace_levees_pipes(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: pipes.

```sql
SELECT * FROM usace_levees_pipes(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `PIPE_ID` | varchar | Unique id of the pipe (drain through the levee). NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `LEVEE_STATION_CODE` | varchar | Stationing in feet along the levee from its designated starting point, written like 120+00. |
| `MATERIAL` | varchar | Pipe material: Concrete, Corrugated Metal, Steel, Galvanized Steel, Polyvinyl Chloride, Plastic, Aluminum, Brick, … |
| `DIAMETER_INCHES` | double | Diameter of the pipe, in inches. |
| `GRAV_V_PRESS` | varchar | Flow type: Gravity, Pressurized, Undetermined. |
| `FUNCTION_` | varchar | Describes the operational role or purpose of the feature. |
| `CONSTRUCTION_YEAR` | bigint | Year construction was completed. |
| `INLET_INVERT_ELEVATION_FEET` | double | Invert elevation at the inlet of the pipe, in feet. |
| `OUTLET_INVERT_ELEVATION_FEET` | double | Invert elevation at the outlet of the pipe, in feet. |
| `SURVEY_DATE` | timestamp with time zone | Date of the survey. |
| `DATA_SOURCE` | varchar | Method used to capture the feature: Digitized off of quad sheets, Surveyed using RTK GPS, Surveyed using Total Station, Surveyed using mapping grade GPS, LIDAR, Heads-up digitizing, Design Coordinates, Other, … |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolyline, EPSG:4326 |

### usace_levees_system_routes

`usace_levees_system_routes(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: system routes.

```sql
SELECT * FROM usace_levees_system_routes(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `ROUTE_ID` | double | Unique id of the system route, the measured line along the whole levee system used for its profile. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_TYPE` | varchar | Kind of system: Levee System, Dam-related System, Canal-related System, Channel, In-ground Canal, Elevated Canal, Coastal FRM System, FEMA Only, Under Review. |
| `STATES` | varchar | States the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COUNTIES` | varchar | Counties the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COMMUNITY_NAMES` | varchar | Communities (counties, cities, villages) the feature intersects, computed by the NLD; comma-separated names. |
| `DIVISIONS` | varchar | USACE division(s) the feature falls in, e.g. South Atlantic Division; computed by the NLD. |
| `DISTRICTS` | varchar | USACE district(s) the feature falls in, e.g. Jacksonville; computed by the NLD. |
| `FEMA_REGION_NAMES` | varchar | FEMA region number(s) the feature falls in, e.g. 4; computed by the NLD. |
| `CONGRESSIONAL_DISTRICTS` | varchar | Congressional district number(s) the feature intersects, comma-separated; computed by the NLD. |
| `AIANNH_NAMES` | varchar | American Indian, Alaska Native and Native Hawaiian areas the feature intersects; computed by the NLD. |
| `SPONSORS` | varchar | Organizations (sponsors, owners, operators, inspectors) linked to the levee system, semicolon-separated. |
| `SPONSOR_ROLE` | varchar | Role of each organization in SPONSORS, semicolon-separated in the same order: Owner / sponsor, Maintainer & operator, Owner, maintainer & operator, Inspection, Related Levee Issues Agency. |
| `SPONSOR_TYPE` | varchar | Type of each organization in SPONSORS, semicolon-separated: County Government, Municipal Government, State Government, Federal Government, Flood Control Agency, Public Utility, Private, Highway, … |
| `SYSTEM_AUTHORIZATION` | varchar | Authorization category: USACE Federally Authorized, USACE Operated & Maintained; USACE Federally Authorized, Operated & Maintained by Another Entity; Locally Constructed, Locally Operated and Maintained; Other Federal Agency; Deauthorized. |
| `SYSTEM_IS_USACE` | varchar | Yes when the levee system is a USACE system; empty otherwise. |
| `OVERTOPPING_ACE` | varchar | Annual chance exceedance event (as a fraction, e.g. .01 = 1% ACE) at which the system is first overtopped, from the minimum overtopping event of any one segment; Unknown if not assessed. |
| `REHAB_PROGRAM_STATUS` | varchar | Status in the USACE levee rehabilitation program (RIPSTATUS): Active, Inactive, Not Enrolled, Not Eligible, NA. |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `FEMA_ACCREDITATION_RATING` | varchar | FEMA NFIP accreditation status maintained by FEMA: Accredited Levee System, Provisionally Accredited Levee (PAL) System, Non-Accredited Levee System, A99, No Regulatory Flood Hazard Information Published by FEMA, … |
| `FLOOD_SOURCES` | varchar | Name(s) of the waterbody the levee protects against (e.g. Arkansas River, Lake Pontchartrain), comma-separated. |
| `MIN_HEIGHT` | double | Minimum levee height of the system, in feet (the NLD unit of reference). |
| `MAX_HEIGHT` | double | Maximum levee height of the system, in feet (the NLD unit of reference). |
| `AVERAGE_HEIGHT` | double | Average levee height of the system, in feet (the NLD unit of reference). |
| `SEG_COUNT` | double | Number of levee segments in the system. |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolyline, EPSG:4326 |

### usace_levees_toe_drains

`usace_levees_toe_drains(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: toe drains.

```sql
SELECT * FROM usace_levees_toe_drains(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SEGMENT_ID` | double | Id of the levee segment (FC_SEGMENT) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SEGMENT_NAME` | varchar | Name of the levee segment the feature belongs to. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `TOE_DRAIN_ID` | double | Unique id of the toe drain. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `DRAIN_LENGTH_FEET` | double | Length of the toe drain, in feet. |
| `CONSTRUCTION_YEAR` | bigint | Year the drain was constructed. |
| `SURVEY_DATE` | timestamp with time zone | Date of the survey. |
| `DATA_SOURCE` | varchar | Method used to capture the feature: Digitized off of quad sheets, Surveyed using RTK GPS, Surveyed using Total Station, Surveyed using mapping grade GPS, LIDAR, Heads-up digitizing, Design Coordinates, Other, … |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolyline, EPSG:4326 |

### usace_levees_berms

`usace_levees_berms(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: berms.

```sql
SELECT * FROM usace_levees_berms(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `BERM_ID` | varchar | Unique id of the berm. |
| `FC_SEGMENT_ID` | varchar | Id of the levee segment (FC_SEGMENT) the berm belongs to. |
| `SLOPE` | varchar | Stores the recorded slope ratio for the feature, commonly represented as a horizontal-to-vertical relationship such as 3:1. The value characterizes feature side geometry and supports engineering review and comparison. |
| `WIDTH` | double | Width of the feature measured in feet. |
| `DEPTH` | double | Stores the recorded depth of the feature in international feet, consistent with the NLD unit convention. |
| `BERMMAT` | double | Stores the coded classification of material used to construct the berm. The service domain includes impervious fill categories distinguished by compaction condition and other allowable material classifications, enabling consistent filtering and interpretation. |
| `COMMENTS` | varchar | Free-text description or other information about the berm. |
| `STATUS_IND` | double | Status of the berm: 1 = Decommissioned, 2 = De-authorized, 3 = Abandoned, 4 = Removed, 5 = Current, 6 = Prior Survey. |
| `LAST_EDITED_DATE` | timestamp with time zone | Date the record was last edited (ArcGIS editor tracking). |
| `CREATED_USER` | varchar | User who created the record (ArcGIS editor tracking). |
| `CREATED_DATE` | timestamp with time zone | Date the record was created (ArcGIS editor tracking). |
| `LAST_EDITED_USER` | varchar | User who last edited the record (ArcGIS editor tracking). |
| `BERM_TYPE` | varchar | Purpose of the berm: Seepage, Stability, Seepage and Stability. |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolyline, EPSG:4326 |

### usace_levees_leveed_areas

`usace_levees_leveed_areas(bbox, where => …, max_allowable_offset => …, page_size => …)`: Levees: leveed areas.

```sql
SELECT * FROM usace_levees_leveed_areas(ARRAY[-90.3, 29.85, -89.9, 30.1]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double |  | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail (the default: this service drops the geometry when asked to simplify it); at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `SYSTEM_ID` | double | Id of the levee system (FC_SYSTEM) the feature belongs to. NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `SYSTEM_NAME` | varchar | Name of the levee system the feature belongs to. |
| `LEVEED_ID` | double | Unique id of the leveed area (the floodplain area from which floodwater is excluded by the levee system). NLD key: first two digits = responsible organization (e.g. 34 = Jacksonville, 50 = Portland), next two = feature class, last six = sequence number (state keys use a 4-digit prefix). |
| `STATES` | varchar | States the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COUNTIES` | varchar | Counties the feature intersects, computed by the NLD from spatial intersection; comma-separated names. |
| `COMMUNITY_NAMES` | varchar | Communities (counties, cities, villages) the feature intersects, computed by the NLD; comma-separated names. |
| `DIVISIONS` | varchar | USACE division(s) the feature falls in, e.g. South Atlantic Division; computed by the NLD. |
| `DISTRICTS` | varchar | USACE district(s) the feature falls in, e.g. Jacksonville; computed by the NLD. |
| `FEMA_REGION_NAMES` | varchar | FEMA region number(s) the feature falls in, e.g. 4; computed by the NLD. |
| `CONGRESSIONAL_DISTRICTS` | varchar | Congressional district number(s) the feature intersects, comma-separated; computed by the NLD. |
| `AIANNH_NAMES` | varchar | American Indian, Alaska Native and Native Hawaiian areas the feature intersects; computed by the NLD. |
| `SPONSORS` | varchar | Organizations (sponsors, owners, operators, inspectors) linked to the levee system, semicolon-separated. |
| `SPONSOR_ROLE` | varchar | Role of each organization in SPONSORS, semicolon-separated in the same order: Owner / sponsor, Maintainer & operator, Owner, maintainer & operator, Inspection, Related Levee Issues Agency. |
| `SPONSOR_TYPE` | varchar | Type of each organization in SPONSORS, semicolon-separated: County Government, Municipal Government, State Government, Federal Government, Flood Control Agency, Public Utility, Private, Highway, … |
| `LEVEED_AREA_METHOD` | varchar | Source data for drawing the leveed area: Hydraulic Modeling, Hydraulic Modeling (FEMA FIRM 1% AEP / 0.2% AEP), Flood Fill Method, Projected Profile Method, Flow Path Method, Manual Digitize, Flood Study, Other. |
| `COMPUTED_TERRAIN_SOURCE` | varchar | Source of the computed data: HEC-RAS Model, Other Modeling Software, LIDAR/DEM (1 meter or better), 3-meter DEM, 10-meter DEM, Minimum data source (topographic map), Other. |
| `TERRAIN_SOURCE_YEAR` | bigint | Year of the source used for the computed data. |
| `EGRESS_NUMBER` | bigint | Number of planned evacuation routes out of the leveed area. |
| `WARNING_SYSTEM` | varchar | Whether there is a flood warning system: Yes or No. |
| `OVERTOPPING_ACE` | varchar | Annual chance exceedance event (as a fraction, e.g. .01 = 1% ACE) at which the system is first overtopped, from the minimum overtopping event of any one segment; Unknown if not assessed. |
| `REHAB_PROGRAM_STATUS` | varchar | Status in the USACE levee rehabilitation program (RIPSTATUS): Active, Inactive, Not Enrolled, Not Eligible, NA. |
| `RESPONSIBLE_ORGANIZATION` | varchar | Organization responsible for the record in the NLD: a USACE district, a FEMA region, a state, or another agency (e.g. Bureau of Reclamation, National Park Service, IBWC). |
| `LEVEED_AREA_SQ_MI` | double | Size of the leveed area, in square miles. |
| `FEMA_ACCREDITATION_RATING` | varchar | FEMA NFIP accreditation status maintained by FEMA: Accredited Levee System, Provisionally Accredited Levee (PAL) System, Non-Accredited Levee System, A99, No Regulatory Flood Hazard Information Published by FEMA, … |
| `FLOOD_SOURCES` | varchar | Name(s) of the waterbody the levee protects against (e.g. Arkansas River, Lake Pontchartrain), comma-separated. |
| `SEG_COUNT` | double | Number of levee segments in the system. |
| `MRT_PROJECT` | varchar | Indicates association with the Mississippi River and Tributaries project. |
| `Shape__Area` | double | Area of the geometry in the service's spatial reference units. |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolygon, EPSG:4326 |

### usace_locks

`usace_locks(bbox, where => …, max_allowable_offset => …, page_size => …)`: Navigation locks.

```sql
SELECT * FROM usace_locks(ARRAY[-92.0, 29.0, -88.0, 32.0]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `ID` | bigint | Internal feature number (unique id). |
| `NDCCODE` | varchar | Unique Navigation Data Center (NDC) dock and lock id. |
| `REGION` | varchar | Geographic region: AT = Atlantic, GL = Great Lakes, GU = Gulf of Mexico, IN = Inland, PC = Pacific Coast. |
| `RIVERCD` | varchar | Lock Performance Monitoring System (LPMS) river code. |
| `LOCKCD` | varchar | LPMS lock code. |
| `CHMBCD` | varchar | LPMS chamber code. |
| `NOCHMB` | bigint | Number of chambers in the lock (1 to 5). |
| `PMSDATA` | varchar | Whether LPMS data is collected at the lock site: Y or N. |
| `NAVSTR` | varchar | Structure (lock) name. |
| `CHAMBN` | varchar | Chamber name: MAIN = main chamber, MAIN1 = secondary main chamber, CNTRL = control chamber, AUXILLARY = auxiliary chamber. |
| `CHB1` | varchar | Classification of the structure: M = Main, A = Auxiliary, C = Control structure. |
| `STR1` | varchar | Type of structure: L = Lock and Dam, F = Flood Gate, C = Control Structure, B = Barrier. |
| `PMSNAME` | varchar | Lock name as used in the Lock Performance Monitoring System (LPMS). |
| `STATUS` | varchar | Status of the lock: 1 = Operational, 2 = Seasonal, 5 = Caretaker, 6 = Inoperable, 7 = Closed with open gates, 8 = Replaced. |
| `RIVER` | varchar | Name of the river. |
| `RIVERMI` | double | River mile point of the structure. |
| `BANK` | varchar | Side of the river the lock is on: L = left bank, R = right bank, C = center. |
| `LIFT` | double | Lift, the distance from empty to full, in feet. |
| `LENGTH` | double | Chamber length, in feet. |
| `CHMBUL` | double | Usable chamber length, in feet. |
| `WIDTH` | double | Chamber width, in feet. |
| `CHMBUW` | double | Usable chamber width, in feet. |
| `AUDPA` | double | Authorized channel depth above the lock, in feet. |
| `AUDPB` | double | Authorized channel depth below the lock, in feet. |
| `UPDPTHMS` | double | Depth over the upper miter sill, in feet. |
| `LWDPTHMS` | double | Depth over the lower miter sill, in feet. |
| `YEAROPEN` | double | Year the structure opened (four-digit year). |
| `GATETYPE` | varchar | Free-text physical description of the gate. |
| `GATE` | varchar | Type of gate: 1 or 2 = Miter, 3 = Sector, 4 = Tainter, 5 = Vertical and Submersible, 6 = Leaf, 7 = Replaced (see GATETYPE). |
| `CHNLGTH` | double | Channel length, in feet. |
| `CHNDPTHA` | double | Channel depth above the lock, in feet. |
| `CHNDPTHB` | double | Channel depth below the lock, in feet (the BTS dictionary labels it 'Channel width (below)'). |
| `CHNWDTHA` | double | Channel width above the lock, in feet. |
| `CHNWDTHB` | double | Channel width below the lock, in feet. |
| `WWPRJCT` | varchar | Name of the waterway project. |
| `MOORING` | varchar | Whether mooring devices are present: Y = Yes, N = No, L = None. |
| `MULTI` | varchar | Additional uses of the structure, as letter codes: N = Navigation, R = Recreation, C = Commercial, P = Power, F = Flood Control, I = Irrigation. |
| `DIVISION` | varchar | USACE division code, e.g. LRD = Great Lakes and Ohio River, MVD = Mississippi Valley, NAD = North Atlantic, NWD = Northwestern, SAD, SPD, SWD. |
| `DISTRICT` | varchar | USACE district code, e.g. LRP = Pittsburgh, MVR = Rock Island, MVS = St. Louis, NWP = Portland, SWT = Tulsa, …. |
| `STATE` | varchar | USPS state abbreviation of the lock. |
| `MAINT1` | varchar | Who maintains the lock: 1 or Y = USACE, 4 = State, 7 = Contractor, 8 = Caretaker. |
| `OPER1` | varchar | Who operates the lock: 1 = USACE, 4 = State, 5 = Local (city), 7 = Contractor, 8 = Caretaker. |
| `OWNER1` | varchar | Who owns the lock: 1 = USACE, 2 = TVA, 4 = State. |
| `TOWN` | varchar | Town of the structure (USGS GNIS name). |
| `COUNTY1` | varchar | County or parish name (USGS GNIS). |
| `MOORING_R` | varchar | Free-text remarks about mooring. |
| `geometry` | varchar (WKT) | esriGeometryPoint, EPSG:4326 |

### usace_ports

`usace_ports(bbox, where => …, max_allowable_offset => …, page_size => …)`: Principal ports.

```sql
SELECT * FROM usace_ports(ARRAY[-95.6, 29.6, -95.2, 29.9]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 2000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `OBJECTID` | bigint | Row id assigned by ArcGIS. |
| `RANK` | double | Rank of the port by total tonnage among the top 150 principal ports (1 = largest). |
| `PORT` | double | USACE port code assigned by the Waterborne Commerce Statistics Center. |
| `TYPE` | varchar | Port type by geography: Coastal, Inland, Great Lakes. |
| `PORTNAME` | varchar | Port name. |
| `TOTAL` | double | Total commodity tonnage handled at the port in the calendar year, in short tons. |
| `DOMESTIC` | double | Domestic commodity tonnage, in short tons. |
| `FOREIGN_` | double | FOREIGN |
| `IMPORTS` | double | Foreign import tonnage into the port, in short tons. |
| `EXPORTS` | double | Foreign export tonnage from the port, in short tons. |
| `Shape__Area` | double | Area of the geometry in the service's spatial reference units. |
| `Shape__Length` | double | Length of the geometry in the service's spatial reference units. |
| `geometry` | varchar (WKT) | esriGeometryPolygon, EPSG:4326 |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One worker asks the ArcGIS server for pages of GeoJSON with only the columns of the function, or with
all fields if their names are too long for a URL. It asks for one page, then for 2
and 4 at a time, until a page is not full and the server does not say that there is more. Features are parsed a few
MB at a time, because they take several times the memory of their text.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:usace` builds `bazel-bin/usace.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

- `unit_test` tests the parts of the reader.
- `read_test` runs the compiled extension with `dbdcx-driver`, which answers its requests with short excerpts of real answers
  in `tests/`.
- `hyper_test_chromium` installs the extension in Hyper and plans the functions there. It sends no requests.

### How this repository uses the SDK

The SDK is the Bazel module `dbdcx`, pinned to a commit in `MODULE.bazel`. It brings the rule `dbdcx_rust`, the crate
`dbdcx` with its Arrow crates, the test hosts and the lint tests. Bazel reads some things only from the root module, so
this repository repeats them and has to update them with the pin:

- the Rust toolchain (`MODULE.bazel`)
- `.bazelversion`, and the flags of `.bazelrc`, e.g. for the isolated crates of the SDK
- the SDK workflow commit in `.github/workflows/build.yml` and `.github/workflows/release.yml`

To change the SDK and the extension together, point Bazel to a local checkout in `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

Afterwards push the SDK, update `commit` in `MODULE.bazel` and in both workflows, and test without the override.

## License

The functions are from [duckdb-opendata](https://github.com/am2222/duckdb-opendata), which is under the
[MIT license](../LICENSE-duckdb-opendata). The data:

| Source | License | Attribution |
| --- | --- | --- |
| [usace_dams](https://nid.sec.usace.army.mil/) | Public Domain (U.S. Government work) | U.S. Army Corps of Engineers, National Inventory of Dams, via Esri's U.S. federal data layers |
| [usace_levees](https://levees.sec.usace.army.mil/) | Public Domain (U.S. Government work) | U.S. Army Corps of Engineers, National Levee Database, via Esri's U.S. federal data layers |
| [usace_locks](https://www.arcgis.com/home/item.html?id=78ef8693f30b40b980737c561ce6b103) | Public Domain (U.S. Government work) | U.S. Army Corps of Engineers, Waterborne Commerce Statistics Center |
| [usace_ports](https://www.arcgis.com/home/item.html?id=16d570a7aa054943aabf52b0032a3b57) | Public Domain (U.S. Government work) | U.S. Army Corps of Engineers, Waterborne Commerce Statistics Center |
