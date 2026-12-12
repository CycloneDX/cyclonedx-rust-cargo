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

use serde::{Deserialize, Serialize};
use xml::reader;

use crate::{
    errors::XmlReadError,
    models,
    prelude::NormalizedString,
    utilities::{convert_optional, convert_vec},
    xml::{
        attribute_or_error, optional_attribute, read_f32_tag, read_list_tag, read_simple_tag,
        read_u32_tag, to_xml_read_error, to_xml_write_error, unexpected_element_error,
        write_close_tag, write_simple_option_tag, write_simple_tag, write_start_tag, FromXml,
        ToInnerXml, ToXml,
    },
};

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Occurrences(Vec<Occurrence>);

const OCCURRENCE_TAG: &str = "occurrence";
const OCCURRENCES_TAG: &str = "occurrences";

impl ToXml for Occurrences {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        self.write_xml_named_element(writer, OCCURRENCES_TAG)
    }
}

impl ToInnerXml for Occurrences {
    fn write_xml_named_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
        tag: &str,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, tag)?;

        for occurrence in &self.0 {
            occurrence.write_xml_element(writer)?;
        }

        write_close_tag(writer, tag)?;

        Ok(())
    }
}

impl FromXml for Occurrences {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, crate::errors::XmlReadError>
    where
        Self: Sized,
    {
        read_list_tag(event_reader, element_name, OCCURRENCE_TAG).map(Occurrences)
    }
}

impl From<Occurrences> for models::component::Occurrences {
    fn from(other: Occurrences) -> Self {
        Self(convert_vec(other.0))
    }
}

impl From<models::component::Occurrences> for Occurrences {
    fn from(other: models::component::Occurrences) -> Self {
        Self(convert_vec(other.0))
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Occurrence {
    #[serde(rename = "bom-ref", skip_serializing_if = "Option::is_none")]
    pub bom_ref: Option<String>,
    pub location: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_context: Option<String>,
}

impl From<Occurrence> for models::component::Occurrence {
    fn from(other: Occurrence) -> Self {
        Self {
            bom_ref: other.bom_ref.map(crate::models::bom::BomReference::new),
            location: other.location,
            line: other.line,
            offset: other.offset,
            symbol: other.symbol,
            additional_context: other.additional_context,
        }
    }
}

impl From<models::component::Occurrence> for Occurrence {
    fn from(other: models::component::Occurrence) -> Self {
        Self {
            bom_ref: other.bom_ref.map(|s| s.0),
            location: other.location,
            line: other.line,
            offset: other.offset,
            symbol: other.symbol,
            additional_context: other.additional_context,
        }
    }
}

const BOM_REF_ATTR: &str = "bom-ref";
const LOCATION_TAG: &str = "location";
const OCCURRENCE_LINE_TAG: &str = "line";
const OFFSET_TAG: &str = "offset";
const SYMBOL_TAG: &str = "symbol";
const ADDITIONAL_CONTEXT_TAG: &str = "additionalContext";

impl ToXml for Occurrence {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        let mut start_tag = xml::writer::XmlEvent::start_element(OCCURRENCE_TAG);

        if let Some(bom_ref) = &self.bom_ref {
            start_tag = start_tag.attr(BOM_REF_ATTR, bom_ref);
        }

        writer
            .write(start_tag)
            .map_err(to_xml_write_error(OCCURRENCE_TAG))?;

        write_simple_tag(writer, LOCATION_TAG, &self.location)?;

        if let Some(line) = self.line {
            write_simple_tag(writer, OCCURRENCE_LINE_TAG, &line.to_string())?;
        }

        if let Some(offset) = self.offset {
            write_simple_tag(writer, OFFSET_TAG, &offset.to_string())?;
        }

        write_simple_option_tag(writer, SYMBOL_TAG, &self.symbol)?;
        write_simple_option_tag(writer, ADDITIONAL_CONTEXT_TAG, &self.additional_context)?;

        write_close_tag(writer, OCCURRENCE_TAG)?;

        Ok(())
    }
}

impl FromXml for Occurrence {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, crate::errors::XmlReadError>
    where
        Self: Sized,
    {
        let bom_ref = optional_attribute(attributes, BOM_REF_ATTR);
        let mut location: Option<String> = None;
        let mut line: Option<u32> = None;
        let mut offset: Option<u32> = None;
        let mut symbol: Option<String> = None;
        let mut additional_context: Option<String> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;
            match next_element {
                reader::XmlEvent::StartElement { name, .. } if name.local_name == LOCATION_TAG => {
                    location = Some(read_simple_tag(event_reader, &name)?);
                }
                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == OCCURRENCE_LINE_TAG =>
                {
                    line = Some(read_u32_tag(event_reader, &name)?);
                }
                reader::XmlEvent::StartElement { name, .. } if name.local_name == OFFSET_TAG => {
                    offset = Some(read_u32_tag(event_reader, &name)?);
                }
                reader::XmlEvent::StartElement { name, .. } if name.local_name == SYMBOL_TAG => {
                    symbol = Some(read_simple_tag(event_reader, &name)?);
                }
                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == ADDITIONAL_CONTEXT_TAG =>
                {
                    additional_context = Some(read_simple_tag(event_reader, &name)?);
                }
                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }
                unexpected => return Err(unexpected_element_error(element_name, unexpected)),
            }
        }

        let location = location
            .ok_or_else(|| XmlReadError::required_data_missing(LOCATION_TAG, element_name))?;

        Ok(Self {
            bom_ref,
            location,
            line,
            offset,
            symbol,
            additional_context,
        })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Callstack {
    /// Optional in the schema, a missing list reads as empty
    #[serde(default)]
    pub(crate) frames: Frames,
}

impl Callstack {
    pub fn new(frames: Frames) -> Self {
        Self { frames }
    }
}

impl From<Callstack> for models::component::Callstack {
    fn from(other: Callstack) -> Self {
        Self {
            frames: other.frames.into(),
        }
    }
}

impl From<models::component::Callstack> for Callstack {
    fn from(other: models::component::Callstack) -> Self {
        Self {
            frames: other.frames.into(),
        }
    }
}

const CALLSTACK_TAG: &str = "callstack";
const FRAMES_TAG: &str = "frames";
const FRAME_TAG: &str = "frame";

impl ToInnerXml for Callstack {
    fn write_xml_named_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
        tag: &str,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, tag)?;

        write_start_tag(writer, FRAMES_TAG)?;

        for frame in &self.frames.0 {
            frame.write_xml_element(writer)?;
        }

        write_close_tag(writer, FRAMES_TAG)?;

        write_close_tag(writer, tag)?;

        Ok(())
    }
}

impl ToXml for Callstack {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        self.write_xml_named_element(writer, CALLSTACK_TAG)
    }
}

impl FromXml for Callstack {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, crate::errors::XmlReadError>
    where
        Self: Sized,
    {
        let mut frames = Vec::new();

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == FRAME_TAG => {
                    frames.push(Frame::read_xml_element(event_reader, &name, &attributes)?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }
                _ => (),
            }
        }

        Ok(Self::new(Frames(frames)))
    }
}

#[derive(Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Frames(pub Vec<Frame>);

impl From<Frames> for models::component::Frames {
    fn from(other: Frames) -> Self {
        Self(convert_vec(other.0))
    }
}

impl From<models::component::Frames> for Frames {
    fn from(other: models::component::Frames) -> Self {
        Self(convert_vec(other.0))
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Frame {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) package: Option<String>,
    pub(crate) module: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) function: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) parameters: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) column: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) full_filename: Option<String>,
}

impl From<Frame> for models::component::Frame {
    fn from(other: Frame) -> Self {
        Self {
            package: other.package.map(NormalizedString::new_unchecked),
            module: NormalizedString::new_unchecked(other.module),
            function: other.function.map(NormalizedString::new_unchecked),
            parameters: other.parameters.map(|params| {
                params
                    .into_iter()
                    .map(NormalizedString::new_unchecked)
                    .collect()
            }),
            line: convert_optional(other.line),
            column: convert_optional(other.column),
            full_filename: other.full_filename.map(NormalizedString::new_unchecked),
        }
    }
}

impl From<models::component::Frame> for Frame {
    fn from(other: models::component::Frame) -> Self {
        Self {
            package: other.package.map(|p| p.0),
            module: other.module.0,
            function: other.function.map(|f| f.0),
            parameters: other
                .parameters
                .map(|params| params.into_iter().map(|p| p.0).collect()),
            line: convert_optional(other.line),
            column: convert_optional(other.column),
            full_filename: other.full_filename.map(|f| f.0),
        }
    }
}

const PACKAGE_TAG: &str = "package";
const MODULE_TAG: &str = "module";
const FUNCTION_TAG: &str = "function";
const PARAMETERS_TAG: &str = "parameters";
const PARAMETER_TAG: &str = "parameter";
const LINE_TAG: &str = "line";
const COLUMN_TAG: &str = "column";
const FULL_FILENAME_TAG: &str = "fullFilename";

impl ToXml for Frame {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, FRAME_TAG)?;

        if let Some(package) = &self.package {
            write_simple_tag(writer, PACKAGE_TAG, package)?;
        }

        write_simple_tag(writer, MODULE_TAG, &self.module)?;

        if let Some(function) = &self.function {
            write_simple_tag(writer, FUNCTION_TAG, function)?;
        }

        if let Some(parameters) = &self.parameters {
            write_start_tag(writer, PARAMETERS_TAG)?;
            for parameter in parameters {
                write_simple_tag(writer, PARAMETER_TAG, parameter)?;
            }
            write_close_tag(writer, PARAMETERS_TAG)?;
        }

        if let Some(line) = self.line {
            write_simple_tag(writer, LINE_TAG, line.to_string().as_str())?;
        }

        if let Some(column) = self.column {
            write_simple_tag(writer, COLUMN_TAG, column.to_string().as_str())?;
        }

        if let Some(full_filename) = &self.full_filename {
            write_simple_tag(writer, FULL_FILENAME_TAG, full_filename)?;
        }

        write_close_tag(writer, FRAME_TAG)?;

        Ok(())
    }
}

impl FromXml for Frame {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut package: Option<String> = None;
        let mut module: Option<String> = None;
        let mut function: Option<String> = None;
        let mut parameters: Option<Vec<String>> = None;
        let mut line: Option<u32> = None;
        let mut column: Option<u32> = None;
        let mut full_filename: Option<String> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement { name, .. } if name.local_name == PACKAGE_TAG => {
                    package = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. } if name.local_name == MODULE_TAG => {
                    module = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. } if name.local_name == FUNCTION_TAG => {
                    function = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == PARAMETERS_TAG =>
                {
                    parameters = Some(read_list_tag(event_reader, &name, PARAMETER_TAG)?);
                }

                reader::XmlEvent::StartElement { name, .. } if name.local_name == LINE_TAG => {
                    line = Some(read_u32_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. } if name.local_name == COLUMN_TAG => {
                    column = Some(read_u32_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == FULL_FILENAME_TAG =>
                {
                    full_filename = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }
                _ => (),
            }
        }

        let module =
            module.ok_or_else(|| XmlReadError::required_data_missing(MODULE_TAG, element_name))?;

        Ok(Self {
            package,
            module,
            function,
            parameters,
            line,
            column,
            full_filename,
        })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Identity {
    pub(crate) field: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) confidence: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) concluded_value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) methods: Option<Methods>,
    /// A list of tools references.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tools: Option<ToolsReferences>,
}

impl From<Identity> for models::component::Identity {
    fn from(other: Identity) -> Self {
        Self {
            field: models::component::IdentityField::new_unchecked(other.field),
            confidence: other
                .confidence
                .map(models::component::ConfidenceScore::new),
            concluded_value: other.concluded_value,
            methods: convert_optional(other.methods),
            tools: convert_optional(other.tools),
        }
    }
}

impl From<models::component::Identity> for Identity {
    fn from(other: models::component::Identity) -> Self {
        Self {
            field: other.field.to_string(),
            confidence: other.confidence.map(|s| s.get()),
            concluded_value: other.concluded_value,
            methods: convert_optional(other.methods),
            tools: convert_optional(other.tools),
        }
    }
}

/// 1.6 turned `identity` into an array but still accepts the deprecated 1.5 single object.
#[derive(Debug, Serialize, PartialEq)]
pub(crate) struct IdentityList(pub(crate) Vec<Identity>);

impl<'de> Deserialize<'de> for IdentityList {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum OneOrMany {
            Many(Vec<Identity>),
            One(Identity),
        }

        Ok(match OneOrMany::deserialize(deserializer)? {
            OneOrMany::Many(identities) => Self(identities),
            OneOrMany::One(identity) => Self(vec![identity]),
        })
    }
}

impl From<IdentityList> for Vec<models::component::Identity> {
    fn from(other: IdentityList) -> Self {
        convert_vec(other.0)
    }
}

impl From<Vec<models::component::Identity>> for IdentityList {
    fn from(other: Vec<models::component::Identity>) -> Self {
        Self(convert_vec(other))
    }
}

const IDENTITY_TAG: &str = "identity";
const FIELD_TAG: &str = "field";
const CONFIDENCE_TAG: &str = "confidence";
const CONCLUDED_VALUE_TAG: &str = "concludedValue";
const METHODS_TAG: &str = "methods";
const METHOD_TAG: &str = "method";
const TECHNIQUE_TAG: &str = "technique";
const VALUE_TAG: &str = "value";
const TOOLS_TAG: &str = "tools";
const TOOL_TAG: &str = "tool";
const REF_ATTR: &str = "ref";

impl ToXml for Identity {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, IDENTITY_TAG)?;

        write_simple_tag(writer, FIELD_TAG, &self.field)?;

        if let Some(confidence) = self.confidence {
            write_simple_tag(writer, CONFIDENCE_TAG, confidence.to_string().as_str())?;
        }

        write_simple_option_tag(writer, CONCLUDED_VALUE_TAG, &self.concluded_value)?;

        if let Some(methods) = &self.methods {
            methods.write_xml_element(writer)?;
        }

        if let Some(tool_refs) = &self.tools {
            tool_refs.write_xml_element(writer)?;
        }

        write_close_tag(writer, IDENTITY_TAG)?;

        Ok(())
    }
}

impl FromXml for Identity {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut field: Option<String> = None;
        let mut confidence: Option<f32> = None;
        let mut concluded_value: Option<String> = None;
        let mut methods: Option<Methods> = None;
        let mut tools: Option<ToolsReferences> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement { name, .. } if name.local_name == FIELD_TAG => {
                    field = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == CONFIDENCE_TAG =>
                {
                    confidence = Some(read_f32_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == CONCLUDED_VALUE_TAG =>
                {
                    concluded_value = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == METHODS_TAG => {
                    methods = Some(Methods::read_xml_element(event_reader, &name, &attributes)?);
                }

                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == TOOLS_TAG => {
                    tools = Some(ToolsReferences::read_xml_element(
                        event_reader,
                        &name,
                        &attributes,
                    )?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }
                _ => (),
            }
        }

        let field =
            field.ok_or_else(|| XmlReadError::required_data_missing(FIELD_TAG, element_name))?;

        Ok(Self {
            field,
            confidence,
            concluded_value,
            methods,
            tools,
        })
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Methods(Vec<Method>);

impl From<Methods> for models::component::Methods {
    fn from(other: Methods) -> Self {
        Self(convert_vec(other.0))
    }
}

impl From<models::component::Methods> for Methods {
    fn from(other: models::component::Methods) -> Self {
        Self(convert_vec(other.0))
    }
}

impl ToInnerXml for Methods {
    fn write_xml_named_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
        tag: &str,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, tag)?;

        for method in &self.0 {
            method.write_xml_element(writer)?;
        }

        write_close_tag(writer, tag)?;

        Ok(())
    }
}

impl ToXml for Methods {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        self.write_xml_named_element(writer, METHODS_TAG)
    }
}

impl FromXml for Methods {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut methods: Vec<Method> = Vec::new();

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == METHOD_TAG => {
                    methods.push(Method::read_xml_element(event_reader, &name, &attributes)?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }
                unexpected => return Err(unexpected_element_error(element_name, unexpected)),
            }
        }

        Ok(Self(methods))
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Method {
    pub(crate) technique: String,
    pub(crate) confidence: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) value: Option<String>,
}

impl From<Method> for models::component::Method {
    fn from(other: Method) -> Self {
        Self {
            technique: other.technique,
            confidence: models::component::ConfidenceScore::new(other.confidence),
            value: convert_optional(other.value),
        }
    }
}

impl From<models::component::Method> for Method {
    fn from(other: models::component::Method) -> Self {
        Self {
            technique: other.technique,
            confidence: other.confidence.get(),
            value: convert_optional(other.value),
        }
    }
}

impl ToXml for Method {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, METHOD_TAG)?;

        write_simple_tag(writer, TECHNIQUE_TAG, &self.technique)?;

        write_simple_tag(writer, CONFIDENCE_TAG, self.confidence.to_string().as_str())?;

        if let Some(value) = &self.value {
            write_simple_tag(writer, VALUE_TAG, value)?;
        }

        write_close_tag(writer, METHODS_TAG)?;

        Ok(())
    }
}

impl FromXml for Method {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut technique: Option<String> = None;
        let mut confidence: Option<f32> = None;
        let mut value: Option<String> = None;

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement { name, .. } if name.local_name == TECHNIQUE_TAG => {
                    technique = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. }
                    if name.local_name == CONFIDENCE_TAG =>
                {
                    confidence = Some(read_f32_tag(event_reader, &name)?);
                }

                reader::XmlEvent::StartElement { name, .. } if name.local_name == VALUE_TAG => {
                    value = Some(read_simple_tag(event_reader, &name)?);
                }

                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }
                _ => (),
            }
        }

        let technique = technique
            .ok_or_else(|| XmlReadError::required_data_missing(TECHNIQUE_TAG, element_name))?;
        let confidence = confidence
            .ok_or_else(|| XmlReadError::required_data_missing(CONFIDENCE_TAG, element_name))?;

        Ok(Self {
            technique,
            confidence,
            value,
        })
    }
}

/// A list of Tool References.
#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ToolsReferences(pub Vec<String>);

impl From<ToolsReferences> for models::component::ToolsReferences {
    fn from(other: ToolsReferences) -> Self {
        Self(convert_vec(other.0))
    }
}

impl From<models::component::ToolsReferences> for ToolsReferences {
    fn from(other: models::component::ToolsReferences) -> Self {
        Self(convert_vec(other.0))
    }
}

impl ToXml for ToolsReferences {
    fn write_xml_element<W: std::io::Write>(
        &self,
        writer: &mut xml::EventWriter<W>,
    ) -> Result<(), crate::errors::XmlWriteError> {
        write_start_tag(writer, TOOLS_TAG)?;

        for tool_ref in &self.0 {
            let start_tag = xml::writer::XmlEvent::start_element(TOOL_TAG).attr(REF_ATTR, tool_ref);

            writer
                .write(start_tag)
                .map_err(to_xml_write_error(TOOL_TAG))?;

            write_close_tag(writer, TOOL_TAG)?;
        }

        write_close_tag(writer, TOOLS_TAG)?;

        Ok(())
    }
}

impl FromXml for ToolsReferences {
    fn read_xml_element<R: std::io::Read>(
        event_reader: &mut xml::EventReader<R>,
        element_name: &xml::name::OwnedName,
        _attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<Self, XmlReadError>
    where
        Self: Sized,
    {
        let mut tools: Vec<String> = Vec::new();

        let mut got_end_tag = false;
        while !got_end_tag {
            let next_element = event_reader
                .next()
                .map_err(to_xml_read_error(&element_name.local_name))?;

            match next_element {
                reader::XmlEvent::StartElement {
                    name, attributes, ..
                } if name.local_name == TOOL_TAG => {
                    let attribute = attribute_or_error(&name, &attributes, REF_ATTR)?;
                    tools.push(attribute);
                }
                reader::XmlEvent::EndElement { name, .. } if name.local_name == TOOL_TAG => {
                    // ignore
                }
                reader::XmlEvent::EndElement { name } if &name == element_name => {
                    got_end_tag = true;
                }
                unexpected => return Err(unexpected_element_error(element_name, unexpected)),
            }
        }

        Ok(Self(tools))
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::xml::test::{read_element_from_string, write_element_to_string};

    use super::*;
    use pretty_assertions::assert_eq;

    pub(crate) fn example_occurrences() -> Occurrences {
        Occurrences(vec![Occurrence {
            bom_ref: Some("occurrence-1".to_string()),
            location: "location-1".to_string(),
            line: None,
            offset: None,
            symbol: None,
            additional_context: None,
        }])
    }

    pub(crate) fn corresponding_occurrences() -> models::component::Occurrences {
        models::component::Occurrences(vec![models::component::Occurrence {
            bom_ref: Some(models::bom::BomReference::new("occurrence-1")),
            location: "location-1".to_string(),
            line: None,
            offset: None,
            symbol: None,
            additional_context: None,
        }])
    }

    pub(crate) fn example_callstack() -> Callstack {
        Callstack::new(Frames(vec![Frame {
            package: Some("package-1".to_string()),
            module: "module-1".to_string(),
            function: Some("function".to_string()),
            parameters: None,
            line: Some(10),
            column: Some(20),
            full_filename: Some("full-filename".to_string()),
        }]))
    }

    pub(crate) fn corresponding_callstack() -> models::component::Callstack {
        models::component::Callstack::new(models::component::Frames(vec![
            models::component::Frame {
                package: Some("package-1".into()),
                module: "module-1".into(),
                function: Some("function".into()),
                parameters: None,
                line: Some(10),
                column: Some(20),
                full_filename: Some("full-filename".into()),
            },
        ]))
    }

    pub(crate) fn example_identity() -> Identity {
        Identity {
            field: "group".to_string(),
            confidence: Some(0.5),
            concluded_value: None,
            methods: Some(Methods(vec![Method {
                technique: "technique-1".to_string(),
                confidence: 0.8,
                value: Some("identity-value".to_string()),
            }])),
            tools: Some(ToolsReferences(vec!["tool-ref-1".to_string()])),
        }
    }

    pub(crate) fn corresponding_identity() -> models::component::Identity {
        models::component::Identity {
            field: models::component::IdentityField::Group,
            confidence: Some(models::component::ConfidenceScore::new(0.5)),
            concluded_value: None,
            methods: Some(models::component::Methods(vec![
                models::component::Method {
                    technique: "technique-1".to_string(),
                    confidence: models::component::ConfidenceScore::new(0.8),
                    value: Some("identity-value".to_string()),
                },
            ])),
            tools: Some(models::component::ToolsReferences(vec![
                "tool-ref-1".to_string()
            ])),
        }
    }

    #[test]
    fn it_should_read_xml_occurrences() {
        let input = r#"
<occurrences>
  <occurrence bom-ref="d6bf237e-4e11-4713-9f62-56d18d5e2079">
    <location>/path/to/component</location>
    <line>42</line>
    <offset>16</offset>
    <symbol>exampleSymbol</symbol>
    <additionalContext>Found in source code</additionalContext>
  </occurrence>
  <occurrence bom-ref="b574d5d1-e3cf-4dcd-9ba5-f3507eb1b175">
    <location>/another/path/to/component</location>
  </occurrence>
</occurrences>
"#;
        let actual: Occurrences = read_element_from_string(input);
        let expected = Occurrences(vec![
            Occurrence {
                bom_ref: Some("d6bf237e-4e11-4713-9f62-56d18d5e2079".to_string()),
                location: "/path/to/component".to_string(),
                line: Some(42),
                offset: Some(16),
                symbol: Some("exampleSymbol".to_string()),
                additional_context: Some("Found in source code".to_string()),
            },
            Occurrence {
                bom_ref: Some("b574d5d1-e3cf-4dcd-9ba5-f3507eb1b175".to_string()),
                location: "/another/path/to/component".to_string(),
                line: None,
                offset: None,
                symbol: None,
                additional_context: None,
            },
        ]);
        assert_eq!(actual, expected);
    }

    #[test]
    fn it_should_round_trip_xml_occurrence_details() {
        let occurrences = || {
            Occurrences(vec![Occurrence {
                bom_ref: Some("occurrence-1".to_string()),
                location: "location-1".to_string(),
                line: Some(42),
                offset: Some(7),
                symbol: Some("symbol-1".to_string()),
                additional_context: Some("context-1".to_string()),
            }])
        };
        let xml_output = write_element_to_string(occurrences());
        insta::assert_snapshot!(xml_output);
        let actual: Occurrences = read_element_from_string(xml_output);
        assert_eq!(actual, occurrences());
    }

    #[test]
    fn it_should_round_trip_xml_concluded_value() {
        let identity = || {
            let mut identity = example_identity();
            identity.concluded_value = Some("concluded-value".to_string());
            identity
        };
        let xml_output = write_element_to_string(identity());
        assert!(xml_output.contains("<concludedValue>concluded-value</concludedValue>"));
        let actual: Identity = read_element_from_string(xml_output);
        assert_eq!(actual, identity());
    }

    #[test]
    fn it_should_write_xml_occurrences() {
        let xml_output = write_element_to_string(example_occurrences());
        insta::assert_snapshot!(xml_output);
    }

    #[test]
    fn it_should_read_xml_frame() {
        let input = r#"
<frame>
  <package>com.apache.logging.log4j.core</package>
  <module>Logger.class</module>
  <function>logMessage</function>
  <parameters>
    <parameter>com.acme.HelloWorld</parameter>
    <parameter>Level.INFO</parameter>
    <parameter>null</parameter>
    <parameter>Hello World</parameter>
  </parameters>
  <line>150</line>
  <column>17</column>
  <fullFilename>full-filename.java</fullFilename>
</frame>"#;
        let actual: Frame = read_element_from_string(input);
        let expected = Frame {
            package: Some("com.apache.logging.log4j.core".to_string()),
            module: "Logger.class".to_string(),
            function: Some("logMessage".to_string()),
            parameters: Some(vec![
                "com.acme.HelloWorld".to_string(),
                "Level.INFO".to_string(),
                "null".to_string(),
                "Hello World".to_string(),
            ]),
            line: Some(150),
            column: Some(17),
            full_filename: Some("full-filename.java".to_string()),
        };
        assert_eq!(actual, expected);
    }

    #[test]
    fn it_should_read_xml_callstack() {
        let input = r#"
<callstack>
  <frames>
    <frame>
      <package>com.apache.logging.log4j.core</package>
      <module>Logger.class</module>
      <function>logMessage</function>
      <parameters>
        <parameter>com.acme.HelloWorld</parameter>
        <parameter>Level.INFO</parameter>
        <parameter>null</parameter>
        <parameter>Hello World</parameter>
      </parameters>
      <line>150</line>
      <column>17</column>
      <fullFilename>full-filename.java</fullFilename>
    </frame>
    <frame>
      <module>HelloWorld.class</module>
      <function>main</function>
      <line>20</line>
      <column>12</column>
      <fullFilename>/path/to/HelloWorld.class</fullFilename>
    </frame>
  </frames>
</callstack>"#;
        let actual: Callstack = read_element_from_string(input);
        let expected = Callstack::new(Frames(vec![
            Frame {
                package: Some("com.apache.logging.log4j.core".to_string()),
                module: "Logger.class".to_string(),
                function: Some("logMessage".to_string()),
                parameters: Some(vec![
                    "com.acme.HelloWorld".to_string(),
                    "Level.INFO".to_string(),
                    "null".to_string(),
                    "Hello World".to_string(),
                ]),
                line: Some(150),
                column: Some(17),
                full_filename: Some("full-filename.java".to_string()),
            },
            Frame {
                package: None,
                module: "HelloWorld.class".to_string(),
                function: Some("main".to_string()),
                parameters: None,
                line: Some(20),
                column: Some(12),
                full_filename: Some("/path/to/HelloWorld.class".to_string()),
            },
        ]));
        assert_eq!(actual, expected);
    }

    #[test]
    fn it_should_write_xml_callstack() {
        let callstack = Callstack::new(Frames(vec![
            Frame {
                package: Some("com.apache.logging.log4j.core".to_string()),
                module: "Logger.class".to_string(),
                function: Some("logMessage".to_string()),
                parameters: Some(vec![
                    "com.acme.HelloWorld".to_string(),
                    "Level.INFO".to_string(),
                    "null".to_string(),
                    "Hello World".to_string(),
                ]),
                line: Some(150),
                column: Some(17),
                full_filename: Some("full-filename.java".to_string()),
            },
            Frame {
                package: None,
                module: "HelloWorld.class".to_string(),
                function: None,
                parameters: None,
                line: Some(20),
                column: Some(12),
                full_filename: Some("/path/to/HelloWorld.class".to_string()),
            },
        ]));
        let xml_output = write_element_to_string(callstack);
        insta::assert_snapshot!(xml_output);
    }

    #[test]
    fn it_should_read_xml_tools() {
        let input = r#"
<tools>
  <tool ref="bom-ref-of-tool-that-performed-analysis"/>
</tools>"#;
        let actual: ToolsReferences = read_element_from_string(input);
        let expected = ToolsReferences(vec!["bom-ref-of-tool-that-performed-analysis".to_string()]);
        assert_eq!(actual, expected);
    }

    #[test]
    fn it_should_deserialize_identity_as_array_or_deprecated_object() {
        let array: IdentityList =
            serde_json::from_str(r#"[{"field":"name","confidence":1.0}]"#).unwrap();
        let object: IdentityList =
            serde_json::from_str(r#"{"field":"name","confidence":1.0}"#).unwrap();
        assert_eq!(array, object);
        assert_eq!(array.0.len(), 1);
        assert_eq!(
            serde_json::to_string(&object).unwrap(),
            r#"[{"field":"name","confidence":1.0}]"#
        );
    }

    #[test]
    fn it_should_write_xml_identity() {
        let xml_output = write_element_to_string(example_identity());
        insta::assert_snapshot!(xml_output);
    }

    #[test]
    fn it_should_read_xml_identity() {
        let input = r#"
<identity>
  <field>purl</field>
  <confidence>1</confidence>
  <concludedValue>pkg:maven/com.example/example@1.0.0</concludedValue>
  <methods>
    <method>
      <technique>filename</technique>
      <confidence>0.1</confidence>
      <value>findbugs-project-3.0.0.jar</value>
    </method>
  </methods>
  <tools>
    <tool ref="bom-ref-of-tool-that-performed-analysis"/>
  </tools>
</identity>"#;
        let actual: Identity = read_element_from_string(input);
        let expected = Identity {
            field: "purl".to_string(),
            confidence: Some(1.0),
            concluded_value: Some("pkg:maven/com.example/example@1.0.0".to_string()),
            methods: Some(Methods(vec![Method {
                technique: "filename".to_string(),
                confidence: 0.1,
                value: Some("findbugs-project-3.0.0.jar".to_string()),
            }])),
            tools: Some(ToolsReferences(vec![
                "bom-ref-of-tool-that-performed-analysis".to_string(),
            ])),
        };
        assert_eq!(actual, expected);
    }
}
