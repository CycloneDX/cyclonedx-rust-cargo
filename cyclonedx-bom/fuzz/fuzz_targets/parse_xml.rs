#![no_main]

use cyclonedx_bom::prelude::*;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // XML has no version-detecting entry point, so the first byte picks one.
    let Some((selector, xml)) = data.split_first() else {
        return;
    };
    let version = match selector % 5 {
        0 => SpecVersion::V1_3,
        1 => SpecVersion::V1_4,
        2 => SpecVersion::V1_5,
        3 => SpecVersion::V1_6,
        _ => SpecVersion::V1_7,
    };
    if let Ok(bom) = Bom::parse_from_xml_with_version(xml, version) {
        let _ = bom.validate();
        let _ = bom.output_as_xml(&mut std::io::sink(), version);
    }
});
