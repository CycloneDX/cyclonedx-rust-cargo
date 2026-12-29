/*
 * This file is part of CycloneDX Rust Cargo.
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 *
 * SPDX-License-Identifier: Apache-2.0
 */

//! Schema-valid JSON documents must survive a read and a write unchanged.
//!
//! Each case is a small document using a field the crate once got wrong.

use cyclonedx_bom::models::bom::{Bom, SpecVersion};
use serde_json::{json, Value};
use test_utils::validate_json_with_schema;

fn spec_version_string(version: SpecVersion) -> &'static str {
    match version {
        SpecVersion::V1_3 => "1.3",
        SpecVersion::V1_4 => "1.4",
        SpecVersion::V1_5 => "1.5",
        SpecVersion::V1_6 => "1.6",
        SpecVersion::V1_7 => "1.7",
    }
}

fn wrap(version: SpecVersion, body: Value) -> Value {
    let mut bom = json!({
        "bomFormat": "CycloneDX",
        "specVersion": spec_version_string(version),
        "version": 1,
    });
    bom.as_object_mut()
        .unwrap()
        .extend(body.as_object().expect("body must be an object").clone());
    bom
}

/// Wraps `body` in a BOM for `version`, then checks that the input is
/// schema-valid, parses, writes back out identically, and is still valid.
#[track_caller]
fn assert_round_trip(version: SpecVersion, body: Value) {
    assert_rewrite(version, body.clone(), body);
}

/// Like [`assert_round_trip`], but the output is expected to be `expected`,
/// for documents the crate normalizes (for example by writing out a schema
/// default).
#[track_caller]
fn assert_rewrite(version: SpecVersion, body: Value, expected: Value) {
    let input = wrap(version, body);
    let expected = wrap(version, expected);

    validate_json_with_schema(&input, version)
        .unwrap_or_else(|e| panic!("test input is not schema-valid for {version}: {e:?}"));

    let bom = Bom::parse_json_value_with_version(input, version)
        .unwrap_or_else(|e| panic!("failed to parse for {version}: {e:?}"));

    let mut output = Vec::new();
    bom.output_as_json(&mut output, version)
        .unwrap_or_else(|e| panic!("failed to write for {version}: {e:?}"));
    let output: Value = serde_json::from_slice(&output).unwrap();

    pretty_assertions::assert_eq!(output, expected, "unexpected output for {version}");
    validate_json_with_schema(&output, version)
        .unwrap_or_else(|e| panic!("output is not schema-valid for {version}: {e:?}"));
}

const V1_5_AND_LATER: [SpecVersion; 3] = [SpecVersion::V1_5, SpecVersion::V1_6, SpecVersion::V1_7];

#[test]
fn composition_bom_ref() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "compositions": [{ "bom-ref": "composition-1", "aggregate": "complete" }]
            }),
        );
    }
}

#[test]
fn model_card_bom_ref() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "machine-learning-model",
                    "name": "model",
                    "modelCard": { "bom-ref": "model-card-1" }
                }]
            }),
        );
    }
}

#[test]
fn model_card_dataset_bom_ref() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "machine-learning-model",
                    "name": "model",
                    "modelCard": {
                        "modelParameters": {
                            "datasets": [{ "bom-ref": "dataset-1", "type": "dataset" }]
                        }
                    }
                }]
            }),
        );
    }
}

#[test]
fn workspace_volume_size_allocated() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "formulation": [{
                    "workflows": [{
                        "bom-ref": "workflow-1",
                        "uid": "workflow-1",
                        "taskTypes": ["build"],
                        "workspaces": [{
                            "bom-ref": "workspace-1",
                            "uid": "workspace-1",
                            "volume": { "mode": "filesystem", "sizeAllocated": "10GB" }
                        }]
                    }]
                }]
            }),
        );
    }
}

#[test]
fn performance_metric_confidence_interval() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "machine-learning-model",
                    "name": "model",
                    "modelCard": {
                        "quantitativeAnalysis": {
                            "performanceMetrics": [{
                                "type": "accuracy",
                                "value": "0.9",
                                "confidenceInterval": { "lowerBound": "0.8", "upperBound": "0.95" }
                            }]
                        }
                    }
                }]
            }),
        );
    }
}

#[test]
fn data_governance_responsible_parties() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "machine-learning-model",
                    "name": "model",
                    "modelCard": {
                        "modelParameters": {
                            "datasets": [{
                                "type": "dataset",
                                "governance": {
                                    "owners": [{ "organization": { "name": "Acme" } }],
                                    "stewards": [{ "contact": { "name": "Jane" } }]
                                }
                            }]
                        }
                    }
                }]
            }),
        );
    }
}
#[test]
fn model_card_dataset_reference() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "machine-learning-model",
                    "name": "model",
                    "modelCard": {
                        "modelParameters": { "datasets": [{ "ref": "training-data" }] }
                    }
                }]
            }),
        );
    }
}

#[test]
fn licensing_with_only_some_fields() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "components": [{
                    "type": "library",
                    "name": "commercial",
                    "licenses": [{
                        "license": {
                            "name": "Commercial",
                            "licensing": { "altIds": ["acme-eula"] }
                        }
                    }]
                }]
            }),
        );
    }
}

const V1_4_AND_LATER: [SpecVersion; 4] = [
    SpecVersion::V1_4,
    SpecVersion::V1_5,
    SpecVersion::V1_6,
    SpecVersion::V1_7,
];

#[test]
fn affected_version_without_status_defaults_to_affected() {
    let vulnerability = |status: Option<&str>| {
        let mut version = json!({ "version": "1.0" });
        if let Some(status) = status {
            version["status"] = json!(status);
        }
        json!({
            "vulnerabilities": [{
                "id": "CVE-2021-44228",
                "affects": [{ "ref": "component-1", "versions": [version] }]
            }]
        })
    };
    for version in V1_4_AND_LATER {
        assert_rewrite(
            version,
            vulnerability(None),
            vulnerability(Some("affected")),
        );
    }
}

#[test]
fn bom_without_a_version_defaults_to_one() {
    for version in V1_5_AND_LATER {
        let input =
            json!({ "bomFormat": "CycloneDX", "specVersion": spec_version_string(version) });
        validate_json_with_schema(&input, version).expect("input should be schema-valid");

        let bom = Bom::parse_json_value_with_version(input, version)
            .unwrap_or_else(|e| panic!("failed to parse for {version}: {e:?}"));
        assert_eq!(bom.version, 1);
    }
}

#[test]
fn bom_without_a_version_is_rejected_before_1_5() {
    for version in [SpecVersion::V1_3, SpecVersion::V1_4] {
        let input =
            json!({ "bomFormat": "CycloneDX", "specVersion": spec_version_string(version) });
        assert!(Bom::parse_json_value_with_version(input, version).is_err());
    }
}

#[test]
fn environment_variable_property_without_a_value() {
    let formulation = |value: Option<&str>| {
        let mut property = json!({ "name": "ONLY_NAME" });
        if let Some(value) = value {
            property["value"] = json!(value);
        }
        json!({
            "formulation": [{
                "workflows": [{
                    "bom-ref": "workflow-1",
                    "uid": "workflow-1",
                    "taskTypes": ["build"],
                    "inputs": [{ "environmentVars": [property, "RAW"] }]
                }]
            }]
        })
    };
    for version in [SpecVersion::V1_6, SpecVersion::V1_7] {
        assert_rewrite(version, formulation(None), formulation(Some("")));
    }
}

fn workflow_with(inputs: Value, outputs: Value) -> Value {
    json!({
        "formulation": [{
            "workflows": [{
                "bom-ref": "workflow-1",
                "uid": "workflow-1",
                "taskTypes": ["build"],
                "inputs": inputs,
                "outputs": outputs
            }]
        }]
    })
}

#[test]
fn formulation_inputs_and_outputs() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            workflow_with(
                json!([{ "resource": { "ref": "component-1" } }, { "parameters": [{ "name": "level" }] }]),
                json!([{ "data": { "content": "done" } }]),
            ),
        );
    }
}

#[test]
fn formulation_input_or_output_with_several_one_of_arms_is_rejected() {
    let resource = json!({ "ref": "component-1" });
    let data = json!({ "content": "done" });
    for version in V1_5_AND_LATER {
        for (inputs, outputs) in [
            (
                json!([{ "resource": resource, "data": data }]),
                json!([{ "data": data }]),
            ),
            (
                json!([{ "data": data }]),
                json!([{ "resource": resource, "data": data }]),
            ),
            (
                json!([{ "properties": [{ "name": "only" }] }]),
                json!([{ "data": data }]),
            ),
        ] {
            let input = wrap(version, workflow_with(inputs, outputs));
            assert!(
                validate_json_with_schema(&input, version).is_err(),
                "the schema should reject this for {version}"
            );
            assert!(
                Bom::parse_json_value_with_version(input, version).is_err(),
                "an arm would be silently dropped for {version}"
            );
        }
    }
}

fn certificate_with(properties: Value) -> Value {
    json!({
        "components": [{
            "type": "cryptographic-asset",
            "name": "certificate",
            "cryptoProperties": { "assetType": "certificate", "certificateProperties": properties }
        }]
    })
}

#[test]
fn certificate_states_and_extensions() {
    assert_round_trip(
        SpecVersion::V1_7,
        certificate_with(json!({
            "certificateState": [{ "state": "active" }, { "name": "parked", "description": "kept aside" }],
            "certificateExtensions": [
                { "commonExtensionName": "keyUsage", "commonExtensionValue": "digitalSignature" },
                { "customExtensionName": "1.2.3.4", "customExtensionValue": "x" }
            ]
        })),
    );
}

#[test]
fn certificate_state_or_extension_mixing_one_of_arms_is_rejected() {
    for properties in [
        json!({ "certificateState": [{ "state": "active", "name": "parked" }] }),
        json!({ "certificateExtensions": [{
            "commonExtensionName": "keyUsage",
            "commonExtensionValue": "digitalSignature",
            "customExtensionName": "1.2.3.4"
        }] }),
    ] {
        let input = wrap(SpecVersion::V1_7, certificate_with(properties.clone()));
        assert!(
            validate_json_with_schema(&input, SpecVersion::V1_7).is_err(),
            "the schema should reject {properties}"
        );
        assert!(
            Bom::parse_json_value_with_version(input, SpecVersion::V1_7).is_err(),
            "{properties} should be rejected"
        );
    }
}

#[test]
fn deprecated_single_identity_object_is_written_as_a_list() {
    let identity = json!({ "field": "purl", "confidence": 1.0 });
    for version in [SpecVersion::V1_6, SpecVersion::V1_7] {
        let component = |identity: Value| {
            json!({
                "components": [{
                    "type": "library",
                    "name": "library",
                    "evidence": { "identity": identity }
                }]
            })
        };
        assert_rewrite(
            version,
            component(identity.clone()),
            component(json!([identity.clone()])),
        );
    }
}

#[test]
fn evidence_callstack_without_frames() {
    let component = |callstack: Value| {
        json!({
            "components": [{
                "type": "library",
                "name": "library",
                "evidence": { "callstack": callstack }
            }]
        })
    };
    for version in V1_5_AND_LATER {
        assert_rewrite(
            version,
            component(json!({})),
            component(json!({ "frames": [] })),
        );
    }
}

#[test]
fn service_data_flows() {
    for version in V1_5_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "services": [{
                    "name": "stock",
                    "data": [{
                        "flow": "inbound",
                        "classification": "PII",
                        "name": "Consumer to Stock Service",
                        "description": "Traffic to and from the stock service",
                        "governance": { "owners": [{ "organization": { "name": "Acme" } }] },
                        "source": ["https://0.0.0.0"],
                        "destination": ["https://0.0.0.0"]
                    }]
                }]
            }),
        );
    }
}

#[test]
fn license_choice_with_both_license_and_expression_is_rejected() {
    for version in [
        SpecVersion::V1_3,
        SpecVersion::V1_4,
        SpecVersion::V1_5,
        SpecVersion::V1_6,
        SpecVersion::V1_7,
    ] {
        let input = wrap(
            version,
            json!({
                "components": [{
                    "type": "library",
                    "name": "library",
                    "licenses": [{ "license": { "id": "MIT" }, "expression": "Apache-2.0" }]
                }]
            }),
        );
        assert!(
            validate_json_with_schema(&input, version).is_err(),
            "the schema should reject this for {version}"
        );
        assert!(
            Bom::parse_json_value_with_version(input, version).is_err(),
            "the license would be silently dropped for {version}"
        );
    }
}

fn vulnerability_affecting(versions: Value) -> Value {
    json!({
        "vulnerabilities": [{
            "id": "CVE-2021-44228",
            "affects": [{ "ref": "component-1", "versions": versions }]
        }]
    })
}

#[test]
fn affected_versions_and_ranges() {
    for version in V1_4_AND_LATER {
        assert_round_trip(
            version,
            vulnerability_affecting(json!([
                { "version": "2.14.1", "status": "affected" },
                { "range": "vers:maven/>=2.0.0|<2.15.0", "status": "unaffected" }
            ])),
        );
    }
}

#[test]
fn affected_version_with_both_or_neither_version_and_range_is_rejected() {
    for version in V1_4_AND_LATER {
        for entry in [
            json!({ "version": "2.14.1", "range": "vers:maven/<2.15.0" }),
            json!({ "status": "affected" }),
        ] {
            let input = wrap(version, vulnerability_affecting(json!([entry])));
            assert!(
                validate_json_with_schema(&input, version).is_err(),
                "the schema should reject {entry} for {version}"
            );
            assert!(
                Bom::parse_json_value_with_version(input, version).is_err(),
                "{entry} should be rejected for {version}"
            );
        }
    }
}

#[test]
fn rating_score_keeps_full_precision() {
    for version in V1_4_AND_LATER {
        assert_round_trip(
            version,
            json!({
                "vulnerabilities": [{
                    "id": "CVE-2021-44228",
                    "ratings": [{ "score": 8.123456789, "method": "other" }, { "score": 9.8 }]
                }]
            }),
        );
    }
}

#[test]
fn tools_object_is_written_as_a_legacy_list_before_1_5() {
    let input = wrap(
        SpecVersion::V1_5,
        json!({
            "metadata": {
                "tools": {
                    "components": [{
                        "type": "application",
                        "name": "cargo-cyclonedx",
                        "version": "0.5.0",
                        "supplier": { "name": "CycloneDX" },
                        "hashes": [{ "alg": "SHA-256", "content": "08f9a6b5c2a1e5e4c3d2b1a0f9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0" }],
                        "externalReferences": [{ "type": "website", "url": "https://cyclonedx.org" }]
                    }],
                    "services": [{ "name": "sbom-service", "version": "1", "provider": { "name": "Acme" } }]
                }
            }
        }),
    );
    let bom = Bom::parse_json_value_with_version(input, SpecVersion::V1_5).unwrap();

    for version in [SpecVersion::V1_3, SpecVersion::V1_4] {
        let mut output = Vec::new();
        bom.clone().output_as_json(&mut output, version).unwrap();
        let output: Value = serde_json::from_slice(&output).unwrap();

        let mut tool = json!({
            "vendor": "CycloneDX",
            "name": "cargo-cyclonedx",
            "version": "0.5.0",
            "hashes": [{ "alg": "SHA-256", "content": "08f9a6b5c2a1e5e4c3d2b1a0f9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0" }]
        });
        let service_tool = json!({ "vendor": "Acme", "name": "sbom-service", "version": "1" });
        if version == SpecVersion::V1_4 {
            tool["externalReferences"] =
                json!([{ "type": "website", "url": "https://cyclonedx.org" }]);
        }
        pretty_assertions::assert_eq!(
            output["metadata"]["tools"],
            json!([tool, service_tool]),
            "{version}"
        );
        validate_json_with_schema(&output, version)
            .unwrap_or_else(|e| panic!("output is not schema-valid for {version}: {e:?}"));
    }
}
