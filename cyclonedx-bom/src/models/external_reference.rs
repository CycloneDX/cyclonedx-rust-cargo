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

use once_cell::sync::Lazy;
use regex::Regex;

use crate::external_models::uri::{validate_uri as validate_url, Uri as Url};
use crate::models::hash::Hashes;
use crate::models::property::Properties;
use crate::validation::{Validate, ValidationContext, ValidationError, ValidationResult};

use super::bom::SpecVersion;

/// Represents a way to document systems, sites, and information that may be relevant but which are not included with the BOM.
///
/// Please see the [CycloneDX use case](https://cyclonedx.org/use-cases/#external-references) for more information and examples.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ExternalReference {
    pub external_reference_type: ExternalReferenceType,
    pub url: Uri,
    pub comment: Option<String>,
    pub hashes: Option<Hashes>,
    /// Added in version 1.7
    pub properties: Option<Properties>,
}

impl ExternalReference {
    /// Constructs a new `ExternalReference` with the reference type and url
    /// ```
    /// use cyclonedx_bom::models::external_reference::{ExternalReference, ExternalReferenceType};
    /// use cyclonedx_bom::external_models::uri::Uri;
    ///
    /// let url = Uri::new("https://example.org/support/sbom/portal-server/1.0.0");
    /// let external_reference = ExternalReference::new(ExternalReferenceType::Bom, url);
    /// ```
    pub fn new(external_reference_type: ExternalReferenceType, url: impl Into<Uri>) -> Self {
        Self {
            external_reference_type,
            url: url.into(),
            comment: None,
            hashes: None,
            properties: None,
        }
    }
}

impl Validate for ExternalReference {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_field(
                "external_reference_type",
                &self.external_reference_type,
                |reference_type| validate_external_reference_type_version(reference_type, version),
            )
            .add_field("url", &self.url, |uri| validate_reference_uri(uri, version))
            .add_list("hashes", &self.hashes, |hash| {
                hash.validate_version(version)
            })
            .add_struct_option("properties", self.properties.as_ref(), version)
            .into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ExternalReferences(pub Vec<ExternalReference>);

impl Validate for ExternalReferences {
    fn validate_version(&self, version: SpecVersion) -> ValidationResult {
        ValidationContext::new()
            .add_list("inner", &self.0, |reference| {
                reference.validate_version(version)
            })
            .into()
    }
}

pub fn validate_external_reference_type(
    reference_type: &ExternalReferenceType,
) -> Result<(), ValidationError> {
    if matches!(
        reference_type,
        ExternalReferenceType::UnknownExternalReferenceType(_)
    ) {
        return Err("Unknown external reference type".into());
    }
    Ok(())
}

fn validate_external_reference_type_version(
    reference_type: &ExternalReferenceType,
    version: SpecVersion,
) -> Result<(), ValidationError> {
    validate_external_reference_type(reference_type)?;
    let added_in = reference_type.added_in();
    if version < added_in {
        return Err(format!(
            "External reference type '{reference_type}' requires spec version {added_in} or later"
        )
        .into());
    }
    Ok(())
}

/// Defined via the [CycloneDX XML schema](https://cyclonedx.org/docs/1.3/xml/#type_externalReferenceType).
#[derive(Clone, Debug, PartialEq, Eq, Hash, strum::Display)]
#[strum(serialize_all = "kebab-case")]
pub enum ExternalReferenceType {
    Vcs,
    IssueTracker,
    Website,
    Advisories,
    Bom,
    MailingList,
    Social,
    Chat,
    Documentation,
    Support,
    Distribution,
    DistributionIntake,
    License,
    BuildMeta,
    BuildSystem,
    Other,
    #[doc(hidden)]
    #[strum(default)]
    UnknownExternalReferenceType(String),
    ReleaseNotes,
    SecurityContact,
    ModelCard,
    Log,
    Configuration,
    Evidence,
    Formulation,
    Attestation,
    ThreatModel,
    AdversaryModel,
    RiskAssessment,
    VulnerabilityAssertion,
    ExploitabilityStatement,
    PentestReport,
    StaticAnalysisReport,
    DynamicAnalysisReport,
    RuntimeAnalysisReport,
    ComponentAnalysisReport,
    MaturityReport,
    CertificationReport,
    CodifiedInfrastructure,
    QualityMetrics,
    Poam,
    ElectronicSignature,
    DigitalSignature,
    #[strum(serialize = "rfc-9116")]
    Rfc9116,
    /// Added in 1.7
    Patent,
    /// Added in 1.7
    PatentFamily,
    /// Added in 1.7
    PatentAssertion,
    /// Added in 1.7
    Citation,
    /// Added in 1.6
    SourceDistribution,
}

impl ExternalReferenceType {
    /// The first spec version whose schema lists this type
    fn added_in(&self) -> SpecVersion {
        match self {
            Self::ReleaseNotes => SpecVersion::V1_4,
            Self::DistributionIntake
            | Self::SecurityContact
            | Self::ModelCard
            | Self::Log
            | Self::Configuration
            | Self::Evidence
            | Self::Formulation
            | Self::Attestation
            | Self::ThreatModel
            | Self::AdversaryModel
            | Self::RiskAssessment
            | Self::VulnerabilityAssertion
            | Self::ExploitabilityStatement
            | Self::PentestReport
            | Self::StaticAnalysisReport
            | Self::DynamicAnalysisReport
            | Self::RuntimeAnalysisReport
            | Self::ComponentAnalysisReport
            | Self::MaturityReport
            | Self::CertificationReport
            | Self::CodifiedInfrastructure
            | Self::QualityMetrics
            | Self::Poam => SpecVersion::V1_5,
            Self::ElectronicSignature
            | Self::DigitalSignature
            | Self::Rfc9116
            | Self::SourceDistribution => SpecVersion::V1_6,
            Self::Patent | Self::PatentFamily | Self::PatentAssertion | Self::Citation => {
                SpecVersion::V1_7
            }
            _ => SpecVersion::V1_3,
        }
    }

    pub fn new_unchecked<A: AsRef<str>>(value: A) -> Self {
        match value.as_ref() {
            "vcs" => Self::Vcs,
            "issue-tracker" => Self::IssueTracker,
            "website" => Self::Website,
            "advisories" => Self::Advisories,
            "bom" => Self::Bom,
            "mailing-list" => Self::MailingList,
            "social" => Self::Social,
            "chat" => Self::Chat,
            "documentation" => Self::Documentation,
            "support" => Self::Support,
            "distribution" => Self::Distribution,
            "distribution-intake" => Self::DistributionIntake,
            "license" => Self::License,
            "build-meta" => Self::BuildMeta,
            "build-system" => Self::BuildSystem,
            "release-notes" => Self::ReleaseNotes,
            "security-contact" => Self::SecurityContact,
            "model-card" => Self::ModelCard,
            "log" => Self::Log,
            "configuration" => Self::Configuration,
            "evidence" => Self::Evidence,
            "formulation" => Self::Formulation,
            "attestation" => Self::Attestation,
            "threat-model" => Self::ThreatModel,
            "adversary-model" => Self::AdversaryModel,
            "risk-assessment" => Self::RiskAssessment,
            "vulnerability-assertion" => Self::VulnerabilityAssertion,
            "exploitability-statement" => Self::ExploitabilityStatement,
            "pentest-report" => Self::PentestReport,
            "static-analysis-report" => Self::StaticAnalysisReport,
            "dynamic-analysis-report" => Self::DynamicAnalysisReport,
            "runtime-analysis-report" => Self::RuntimeAnalysisReport,
            "component-analysis-report" => Self::ComponentAnalysisReport,
            "maturity-report" => Self::MaturityReport,
            "certification-report" => Self::CertificationReport,
            "codified-infrastructure" => Self::CodifiedInfrastructure,
            "quality-metrics" => Self::QualityMetrics,
            "poam" => Self::Poam,
            "electronic-signature" => Self::ElectronicSignature,
            "digital-signature" => Self::DigitalSignature,
            "rfc-9116" => Self::Rfc9116,
            "patent" => Self::Patent,
            "patent-family" => Self::PatentFamily,
            "patent-assertion" => Self::PatentAssertion,
            "citation" => Self::Citation,
            "source-distribution" => Self::SourceDistribution,
            "other" => Self::Other,
            unknown => Self::UnknownExternalReferenceType(unknown.to_string()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Uri {
    Url(Url),
    BomLink(BomLink),
}

/// Validates an [`Uri`], the [`Uri::BomLink`] variant was added in 1.5 only.
fn validate_reference_uri(uri: &Uri, version: SpecVersion) -> Result<(), ValidationError> {
    match uri {
        Uri::Url(url) => validate_url(url),
        Uri::BomLink(bom_link) => validate_bom_link(bom_link, version),
    }
}

impl From<Url> for Uri {
    fn from(url: Url) -> Self {
        if url.is_bomlink() {
            Self::BomLink(BomLink(url.to_string()))
        } else {
            Self::Url(url)
        }
    }
}

impl std::fmt::Display for Uri {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Uri::Url(uri) => uri.to_string(),
            Uri::BomLink(link) => link.0.to_string(),
        };
        write!(f, "{s}")
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BomLink(pub String);

fn validate_bom_link(bom_link: &BomLink, version: SpecVersion) -> Result<(), ValidationError> {
    if version < SpecVersion::V1_5 {
        return Err("BOM-Link not supported before version 1.5".into());
    }

    static BOM_LINK_REGEX: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"^urn:cdx:[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/[1-9][0-9]*(#.+)?$").unwrap()
    });

    if !BOM_LINK_REGEX.is_match(&bom_link.0) {
        return Err(ValidationError::new("Invalid BOM-Link"));
    }

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::{
        models::hash::{Hash, HashValue},
        validation,
    };

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_convert_url_into_uri() {
        let url = Url("https://example.com".to_string());
        assert_eq!(Uri::Url(Url("https://example.com".to_string())), url.into());
    }

    #[test]
    fn it_should_convert_url_into_bomlink() {
        let url = Url("urn:cdx:f08a6ccd-4dce-4759-bd84-c626675d60a7/1".to_string());
        assert_eq!(
            Uri::BomLink(BomLink(
                "urn:cdx:f08a6ccd-4dce-4759-bd84-c626675d60a7/1".to_string()
            )),
            url.into()
        );
    }

    #[test]
    fn it_should_validate_external_reference_with_bomlink_correctly() {
        let url = Uri::BomLink(BomLink(
            "urn:cdx:f08a6ccd-4dce-4759-bd84-c626675d60a7/1".to_string(),
        ));

        let external_reference = ExternalReference {
            properties: None,
            external_reference_type: ExternalReferenceType::Bom,
            url,
            comment: Some("Comment".to_string()),
            hashes: Some(Hashes(vec![])),
        };

        assert!(external_reference
            .validate_version(SpecVersion::V1_5)
            .passed());
        assert!(external_reference
            .validate_version(SpecVersion::V1_4)
            .has_errors());
        assert!(external_reference
            .validate_version(SpecVersion::V1_3)
            .has_errors());
    }

    #[test]
    fn it_should_pass_validation() {
        let validation_result = ExternalReferences(vec![
            ExternalReference {
                properties: None,
                external_reference_type: ExternalReferenceType::Bom,
                url: Uri::Url(Url("https://example.com".to_string())),
                comment: Some("Comment".to_string()),
                hashes: Some(Hashes(vec![])),
            },
            ExternalReference {
                properties: None,
                external_reference_type: ExternalReferenceType::Bom,
                url: Uri::BomLink(BomLink(
                    "urn:cdx:f08a6ccd-4dce-4759-bd84-c626675d60a7/1".to_string(),
                )),
                comment: Some("Comment".to_string()),
                hashes: Some(Hashes(vec![])),
            },
            ExternalReference {
                properties: None,
                external_reference_type: ExternalReferenceType::Bom,
                url: Uri::BomLink(BomLink(
                    "urn:cdx:f08a6ccd-4dce-4759-bd84-c626675d60a7/1#componentA".to_string(),
                )),
                comment: Some("Comment".to_string()),
                hashes: Some(Hashes(vec![])),
            },
        ])
        .validate_version(SpecVersion::V1_5);

        assert!(validation_result.passed());
    }

    #[test]
    fn it_should_fail_validation() {
        let validation_result = ExternalReferences(vec![
            ExternalReference {
                properties: None,
                external_reference_type: ExternalReferenceType::UnknownExternalReferenceType(
                    "unknown reference type".to_string(),
                ),
                url: Uri::Url(Url("invalid uri".to_string())),
                comment: Some("Comment".to_string()),
                hashes: Some(Hashes(vec![Hash {
                    alg: crate::models::hash::HashAlgorithm::MD5,
                    content: HashValue("invalid hash".to_string()),
                }])),
            },
            ExternalReference {
                properties: None,
                external_reference_type: ExternalReferenceType::UnknownExternalReferenceType(
                    "unknown reference type".to_string(),
                ),
                url: Uri::BomLink(BomLink("invalid bom-link".to_string())),
                comment: Some("Comment".to_string()),
                hashes: Some(Hashes(vec![Hash {
                    alg: crate::models::hash::HashAlgorithm::MD5,
                    content: HashValue("invalid hash".to_string()),
                }])),
            },
        ])
        .validate_version(SpecVersion::V1_5);

        assert_eq!(
            validation_result,
            validation::list(
                "inner",
                [
                    (
                        0,
                        vec![
                            validation::field(
                                "external_reference_type",
                                "Unknown external reference type"
                            ),
                            validation::field("url", "Uri does not conform to RFC 3986"),
                            validation::list(
                                "hashes",
                                [(
                                    0,
                                    validation::list(
                                        "inner",
                                        [(
                                            0,
                                            validation::field(
                                                "content",
                                                "HashValue does not match regular expression"
                                            )
                                        )]
                                    )
                                )]
                            )
                        ]
                    ),
                    (
                        1,
                        vec![
                            validation::field(
                                "external_reference_type",
                                "Unknown external reference type"
                            ),
                            validation::field("url", "Invalid BOM-Link"),
                            validation::list(
                                "hashes",
                                [(
                                    0,
                                    validation::list(
                                        "inner",
                                        [(
                                            0,
                                            validation::field(
                                                "content",
                                                "HashValue does not match regular expression"
                                            )
                                        )]
                                    )
                                )]
                            )
                        ]
                    )
                ]
            )
        );
    }

    #[test]
    fn it_should_gate_external_reference_types_by_version() {
        let gate = |name: &str, version| {
            validate_external_reference_type_version(
                &ExternalReferenceType::new_unchecked(name),
                version,
            )
            .is_ok()
        };
        assert!(gate("website", SpecVersion::V1_3));
        assert!(!gate("release-notes", SpecVersion::V1_3));
        assert!(gate("release-notes", SpecVersion::V1_4));
        assert!(!gate("model-card", SpecVersion::V1_4));
        assert!(gate("model-card", SpecVersion::V1_5));
        assert!(!gate("rfc-9116", SpecVersion::V1_5));
        assert!(gate("rfc-9116", SpecVersion::V1_6));
        assert!(!gate("patent", SpecVersion::V1_6));
        assert!(gate("patent", SpecVersion::V1_7));
        assert!(!gate("bogus", SpecVersion::V1_7));
    }
}
