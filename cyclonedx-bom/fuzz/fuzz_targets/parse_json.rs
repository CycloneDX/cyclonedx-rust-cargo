#![no_main]

use cyclonedx_bom::prelude::*;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Detect the spec version from the document, as a consumer of untrusted SBOMs would.
    if let Ok(bom) = Bom::parse_from_json(data) {
        let _ = bom.validate();
        // Writing a parsed BOM back out must not panic either.
        let version = bom.spec_version;
        let _ = bom.output_as_json(&mut std::io::sink(), version);
    }
});
