use edid_seria::{
    CtaDataBlockKind, DisplayIdDataBlockKind, DisplayIdDataBlockView, EDID_BLOCK_SIZE, Edid,
    EdidBlock, ExtensionError, all_presets, dtd_fits,
};

fn display_id_views(
    block: &EdidBlock,
    kind: DisplayIdDataBlockKind,
) -> Result<Vec<DisplayIdDataBlockView>, ExtensionError> {
    block.display_id_scan()?.views(kind)
}

#[test]
fn preset_dtds_roundtrip_through_strict_writer() {
    for timing in all_presets() {
        let mut block = EdidBlock::new_default();
        match block.write_detailed_checked(0, timing) {
            Ok(()) => {
                block.update_checksum();
                let decoded = block.read_detailed_with_flags(0).unwrap();
                assert_eq!(decoded.timing.h_active, timing.h_active);
                assert_eq!(decoded.timing.v_active, timing.v_active);
                assert_eq!(block.validate(), Ok(()));
            }
            Err(_) => assert!(!dtd_fits(timing)),
        }
    }
}

#[test]
fn display_capabilities_aggregates_cta_and_displayid_with_sources_and_vrr_conflict() {
    use edid_seria::{CtaDataBlock, DisplayIdDataBlock, Edid, EdidBlock};

    let base = EdidBlock::new_default();
    let cta = EdidBlock::from_cta_data_blocks(
        3,
        &[
            CtaDataBlock {
                tag: 1,
                payload: vec![(1 << 3) | 1, 0b0000_0111, 0b011],
            },
            CtaDataBlock {
                tag: 7,
                payload: vec![0x1A, 0x01, 48, 144],
            },
        ],
    )
    .unwrap();

    let display_id = EdidBlock::from_display_id_data_blocks(
        0x20,
        2,
        0,
        &[
            DisplayIdDataBlock {
                tag: 0x25,
                revision: 0,
                payload: vec![0xED, 0xE2, 0x06, 0xED, 0xE2, 0x06, 48, 165, 0x80],
            },
            DisplayIdDataBlock {
                tag: 0x22,
                revision: 0,
                payload: vec![
                    // 20-byte Type VII detailed timing (1920x1080 @ 60)
                    0xCC, 0x05, 0x00, 0x80, 0x7F, 0x07, 0x17, 0x01, 0x57, 0x80, 0x2B, 0x00, 0x37,
                    0x04, 0x2C, 0x00, 0x03, 0x00, 0x04, 0x00,
                ],
            },
        ],
    )
    .unwrap();

    let edid = Edid {
        base,
        extensions: vec![cta, display_id],
    };
    let caps = edid.display_capabilities();
    let _ = edid_seria::DisplayTiming::Detailed;
    let _ = edid_seria::DisplayTiming::DisplayIdDetailed;

    assert!(caps.audio.len() == 1);
    assert_eq!(caps.audio[0].descriptor.format, 1);

    // VRR: CTA Adaptive-Sync (48..144) and DisplayID dynamic range (48..165).
    assert_eq!(caps.vrr_ranges.len(), 2);
    let cta_vrr = caps
        .vrr_ranges
        .iter()
        .find(|r| matches!(r.source, edid_seria::CapabilitySource::CtaExtension { .. }))
        .unwrap();
    assert_eq!((cta_vrr.min_hz, cta_vrr.max_hz), (48, 144));
    let did_vrr = caps
        .vrr_ranges
        .iter()
        .find(|r| {
            matches!(
                r.source,
                edid_seria::CapabilitySource::DisplayIdExtension { .. }
            )
        })
        .unwrap();
    assert_eq!((did_vrr.min_hz, did_vrr.max_hz), (48, 165));

    // Safe intersection is (48, 144).
    assert_eq!(caps.vrr_safe_intersection(), Some((48, 144)));
    assert!(!caps.has_vrr_conflict());

    // Timings: DisplayID detailed + Base detailed captured.
    assert!(
        caps.timings
            .iter()
            .any(|t| matches!(t.timing, edid_seria::DisplayTiming::DisplayIdDetailed(_)))
    );
}

#[test]
fn displayid_cta_vic_bitmap_aggregates_as_enumerated_vics() {
    use edid_seria::{DisplayIdDataBlock, DisplayTiming};

    let display_id = EdidBlock::from_display_id_data_blocks(
        0x20,
        2,
        0,
        &[DisplayIdDataBlock {
            tag: 0x08,
            revision: 0,
            payload: vec![0x03, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80],
        }],
    )
    .unwrap();
    let edid = Edid {
        base: EdidBlock::new_default(),
        extensions: vec![display_id],
    };
    let caps = edid.display_capabilities();
    let vics: Vec<u16> = caps
        .timings
        .iter()
        .filter_map(|timing| match &timing.timing {
            DisplayTiming::Enumerated(enumerated) if enumerated.code_type == 1 => {
                Some(enumerated.code)
            }
            _ => None,
        })
        .collect();
    assert_eq!(vics, vec![1, 2, 16, 64]);
}

#[test]
fn arbitrary_complete_bytes_never_panic_parser() {
    let mut state = 0x9E37_79B9u32;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };

    // 1. Fully random 128-byte slices. The base-header check at bytes 0..8
    //    rejects nearly every input before any extension logic runs, so this
    //    only exercises the shallow rejection path.
    for _ in 0..256 {
        let mut bytes = [0u8; 128];
        for byte in &mut bytes {
            *byte = next() as u8;
        }
        let _ = Edid::from_bytes(&bytes);
    }

    // 2. Structurally valid multi-block EDIDs: force a real EDID header, a
    //    non-zero extension tag, and correct per-block checksums. This carries
    //    the parser past the base-header gate into the extension parse loop,
    //    CTA/DisplayID data-block inspection, and typed view/encoder paths —
    //    none of which the pure-random loop, or a libFuzzer mutation, reaches.
    for _ in 0..1024 {
        let ext_count = (next() % 4) as u8;
        let total = (ext_count as usize + 1) * EDID_BLOCK_SIZE;
        let mut bytes = vec![0u8; total];
        for byte in &mut bytes {
            *byte = next() as u8;
        }
        bytes[..8].copy_from_slice(&[0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00]);
        bytes[126] = ext_count;
        // Force the first extension to alternate between a CTA-861 and a
        // DisplayID block so both typed dispatch paths are exercised; leave
        // the payload bytes random so the block parser still sees garbage.
        if ext_count >= 1 {
            if ext_count.is_multiple_of(2) {
                bytes[128] = 0x02; // CTA-861 tag
            } else {
                bytes[128] = 0x70; // DisplayID tag
            }
        }
        // A conformant base block needs a valid EDID version/revision
        // (bytes 18/19 = 1.4); random bytes there are rejected by
        // validate_base before any extension parsing, which would make this
        // loop cover only the version-check path again.
        bytes[18] = 0x01;
        bytes[19] = 0x04;
        // Repair each block's checksum (base + every extension), after the
        // header/version/tag fixes so the blocks still validate.
        for block_index in 0..total / EDID_BLOCK_SIZE {
            let start = block_index * EDID_BLOCK_SIZE;
            let end = start + EDID_BLOCK_SIZE;
            let sum: u8 = bytes[start..end - 1]
                .iter()
                .fold(0u8, |a, &b| a.wrapping_add(b));
            bytes[end - 1] = (0u8).wrapping_sub(sum);
        }

        // The parse must never panic, and any EDID that parses must round-trip
        // through the checked serializer byte-for-byte.
        if let Ok(edid) = Edid::from_bytes(&bytes) {
            let _ = edid.all_detailed_timings();
            let _ = edid.all_detailed_timings_flagged();
            let _ = edid.monitor_name();
            let _ = edid.serial_number();
            let _ = edid.preferred_timing();
            let stable = edid
                .to_bytes_checked()
                .expect("strictly parsed EDID must pass checked serialization");
            assert_eq!(stable, bytes);
        }
        if let Some(block) = EdidBlock::from_bytes(&bytes) {
            let _ = block.validate();
            let _ = block.cta_header();
            let _ = block.cta_detailed_timings();
            let _ = block.cta_detailed_timings_flagged();
            let _ = block.display_id_header();
            let _ = block.display_id_data_blocks();
            if let Ok(data_blocks) = block.cta_data_blocks() {
                for data_block in data_blocks {
                    if let Ok(view) = data_block.view() {
                        let _ = view.to_data_block();
                    }
                }
            }
        }
    }
}

#[test]
fn extension_kind_exposes_extension_metadata() {
    let mut cta = EdidBlock::new_default();
    cta.raw[0] = 0x02;
    cta.raw[1] = 3;
    cta.update_checksum();
    let cta_kind = cta.extension_kind();
    assert_eq!(cta_kind.cta_revision(), Some(3));
    assert_eq!(cta_kind.display_id_version(), None);
    assert!(matches!(
        cta_kind,
        edid_seria::ExtensionKind::Cta861 { revision: 3 }
    ));

    let mut display_id = EdidBlock::new_default();
    display_id.raw[0] = 0x70;
    display_id.raw[1] = 0x20;
    display_id.update_checksum();
    let display_kind = display_id.extension_kind();
    assert_eq!(display_kind.display_id_version(), Some(0x20));
    assert!(matches!(
        display_kind,
        edid_seria::ExtensionKind::DisplayId { version: 0x20 }
    ));
}

#[test]
fn typed_cta_views_preserve_unknown_and_decode_common_blocks() {
    use edid_seria::{
        CtaAdaptiveSync, CtaColorimetry, CtaDataBlock, CtaDataBlockView, CtaExtendedDataBlockView,
        CtaSpeakerAllocation, CtaVendorSpecificBlock, CtaVideoCapability, CtaVideoMode,
    };

    let video = CtaDataBlock {
        tag: 2,
        payload: vec![0x80 | 16],
    };
    assert_eq!(
        video.view().unwrap(),
        CtaDataBlockView::Video {
            modes: vec![CtaVideoMode {
                vic: 16,
                native: true,
            }],
        }
    );

    let hdr = CtaDataBlock {
        tag: 7,
        payload: vec![0x06, 0x07, 0x01],
    };
    assert!(matches!(
        hdr.view().unwrap(),
        CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdrStaticMetadata { .. })
    ));

    let vsdb = CtaDataBlock {
        tag: 3,
        payload: vec![0x03, 0x0C, 0x00, 0x10, 0x00],
    };
    assert!(matches!(
        vsdb.view().unwrap(),
        CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::Hdmi14b { .. })
    ));

    let spk = CtaDataBlock {
        tag: 4,
        payload: vec![0xAA, 0xBB],
    };
    assert_eq!(
        spk.view().unwrap(),
        CtaDataBlockView::SpeakerAllocation(CtaSpeakerAllocation {
            raw_mask: [0xAA, 0xBB, 0],
        })
    );
    let color = CtaDataBlock {
        tag: 7,
        payload: vec![0x05, 0x80, 0x01],
    };
    assert!(matches!(
        color.view().unwrap(),
        CtaDataBlockView::Extended(CtaExtendedDataBlockView::Colorimetry(CtaColorimetry {
            bt2020_rgb: true,
            ..
        }))
    ));

    let vcap = CtaDataBlock {
        tag: 7,
        payload: vec![0x00, 0xC0],
    };
    assert!(matches!(
        vcap.view().unwrap(),
        CtaDataBlockView::Extended(CtaExtendedDataBlockView::VideoCapability(
            CtaVideoCapability {
                selectable_quantization_range_rgb: true,
                selectable_quantization_range_ycc: true,
                ..
            }
        ))
    ));

    let freesync = CtaDataBlock {
        tag: 3,
        payload: vec![0x1A, 0x00, 0x00, 0x01, 0x01, 48, 144],
    };
    assert!(matches!(
        freesync.view().unwrap(),
        CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::AmdFreeSync {
            min_refresh_hz: Some(48),
            max_refresh_hz: Some(144),
            ..
        })
    ));

    let y420_video = CtaDataBlock {
        tag: 7,
        payload: vec![0x0E, 96, 97],
    };
    assert_eq!(
        y420_video.view().unwrap(),
        CtaDataBlockView::Extended(CtaExtendedDataBlockView::Y420Video {
            modes: vec![
                CtaVideoMode {
                    vic: 96,
                    native: false,
                },
                CtaVideoMode {
                    vic: 97,
                    native: false,
                },
            ],
        })
    );

    let y420_cmdb = CtaDataBlock {
        tag: 7,
        payload: vec![0x0F, 0x01],
    };
    assert_eq!(
        y420_cmdb.view().unwrap(),
        CtaDataBlockView::Extended(CtaExtendedDataBlockView::Y420CapabilityMap {
            raw: vec![0x0F, 0x01],
        })
    );

    let adaptive_sync = CtaDataBlock {
        tag: 7,
        payload: vec![0x1A, 0x01, 48, 144],
    };
    assert_eq!(
        adaptive_sync.view().unwrap(),
        CtaDataBlockView::Extended(CtaExtendedDataBlockView::AdaptiveSync(CtaAdaptiveSync {
            flags: 0x01,
            min_refresh_hz: 48,
            max_refresh_hz: 144,
            raw: vec![0x1A, 0x01, 48, 144],
        }))
    );

    let unknown = CtaDataBlock {
        tag: 5,
        payload: vec![0xAA, 0xBB],
    };
    assert_eq!(
        unknown.view().unwrap(),
        CtaDataBlockView::Unknown {
            tag: 5,
            payload: vec![0xAA, 0xBB],
        }
    );
}

#[test]
fn displayid_views_preserve_unknown_and_parse_embedded_cta() {
    use edid_seria::{
        CtaDataBlockView, DisplayIdDataBlockView, DisplayIdHeader, EdidBlock, ExtensionError,
    };

    let mut block = EdidBlock::new_default();
    block.raw[0] = 0x70;
    block.raw[1] = 0x20;
    block.raw[4] = 0;
    block.raw[2] = 20;
    block.raw[3] = 2;
    // ProductIdentification (tag 0x20): 12-byte payload.
    block.raw[5..20].copy_from_slice(&[
        0x20, 0, 12, // tag, revision 0, length 12
        0x03, 0x0C, 0x00, // IEEE OUI
        0xAA, 0xBB, // product code 0xBBAA
        0, 0, 0, 0,  // no serial
        0,  // no week
        24, // year stored = 2024
        0,  // empty name
    ]);
    block.raw[20..25].copy_from_slice(&[0x81, 1, 2, 0x41, 16]);
    block.raw[25] = block.raw[1..25]
        .iter()
        .fold(0u8, |sum, &byte| sum.wrapping_sub(byte));
    block.update_checksum();

    assert_eq!(
        block.display_id_header().unwrap(),
        DisplayIdHeader {
            revision: 0x20,
            payload_length: 20,
            product_type_or_primary_use: 2,
            extension_count: 0,
        }
    );
    let data_blocks = block.display_id_data_blocks().unwrap();
    assert!(matches!(
        data_blocks[0].view().unwrap(),
        DisplayIdDataBlockView::ProductIdentification { product }
            if product.product_code == 0xBBAA
                && product.vendor_id_is_oui
                && product.year == 2024
    ));
    assert!(matches!(
        data_blocks[1].view().unwrap(),
        DisplayIdDataBlockView::Cta { data_blocks, .. }
            if data_blocks == vec![edid_seria::CtaDataBlock {
                tag: 2,
                payload: vec![16],
            }]
    ));

    let cta_view = data_blocks[1].view().unwrap();
    assert!(matches!(
        cta_view,
        DisplayIdDataBlockView::Cta { data_blocks, .. }
            if matches!(data_blocks[0].view(), Ok(CtaDataBlockView::Video { .. }))
    ));
    block.raw[25] ^= 1;
    assert!(matches!(
        block.display_id_header(),
        Err(ExtensionError::InvalidDisplayIdChecksum { .. })
    ));
}

#[test]
fn real_edid_corpus_parses_and_roundtrips_without_loss() {
    // Sample 1: Standard 1080p 60Hz Base Block with Descriptors (Monitor Name "TEST-1080")
    let mut edid_1080p = [0u8; 128];
    edid_1080p[..8].copy_from_slice(&[0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00]);
    edid_1080p[8..10].copy_from_slice(&[0x04, 0x69]); // "AAA"
    edid_1080p[10..12].copy_from_slice(&[0x01, 0x00]);
    edid_1080p[18] = 0x01;
    edid_1080p[19] = 0x04;
    edid_1080p[20] = 0x80;
    edid_1080p[54..72].copy_from_slice(&[
        0x02, 0x3A, 0x80, 0x18, 0x71, 0x38, 0x2D, 0x40, 0x58, 0x2C, 0x45, 0x00, 0xDD, 0x0C, 0x11,
        0x00, 0x00, 0x1E,
    ]);
    // Monitor name descriptor "TEST-1080" in slot 1
    edid_1080p[72..90].copy_from_slice(&[
        0x00, 0x00, 0x00, 0xFC, 0x00, b'T', b'E', b'S', b'T', b'-', b'1', b'0', b'8', b'0', 0x0A,
        0x20, 0x20, 0x20,
    ]);
    let sum: u8 = edid_1080p[..127]
        .iter()
        .fold(0u8, |acc, &b| acc.wrapping_add(b));
    edid_1080p[127] = (0u8).wrapping_sub(sum);
    let parsed = Edid::from_bytes(&edid_1080p).expect("valid 1080p EDID must parse");
    assert_eq!(parsed.to_bytes(), edid_1080p);
    assert_eq!(parsed.extensions.len(), 0);
    assert_eq!(parsed.base.validate(), Ok(()));
    let decoded_timing = parsed.base.read_detailed(0).unwrap();
    assert_eq!(decoded_timing.h_active, 1920);
    assert_eq!(decoded_timing.v_active, 1080);

    // Sample 2: Multi-block EDID (Base + CTA-861 Extension with Audio/Video/HDR)
    let mut multi_edid = vec![0u8; 256];
    multi_edid[..128].copy_from_slice(&edid_1080p);
    multi_edid[126] = 1; // 1 extension block
    let base_sum: u8 = multi_edid[..127]
        .iter()
        .fold(0u8, |acc, &b| acc.wrapping_add(b));
    multi_edid[127] = (0u8).wrapping_sub(base_sum);

    // Block 1: CTA-861 Rev 3
    multi_edid[128] = 0x02; // Tag: CTA-861
    multi_edid[129] = 0x03; // Rev 3
    multi_edid[130] = 0x04; // DTD offset: 4 (no DTDs, only data blocks)
    multi_edid[131] = 0x00; // Native flags
    let cta_sum: u8 = multi_edid[128..255]
        .iter()
        .fold(0u8, |acc, &b| acc.wrapping_add(b));
    multi_edid[255] = (0u8).wrapping_sub(cta_sum);

    let parsed_multi = Edid::from_bytes(&multi_edid).expect("multi-block EDID must parse");
    assert_eq!(parsed_multi.to_bytes(), multi_edid);
    assert_eq!(parsed_multi.extensions.len(), 1);
    assert_eq!(parsed_multi.base.validate(), Ok(()));
    assert_eq!(parsed_multi.extensions[0].validate(), Ok(()));
    assert_eq!(
        parsed_multi.extensions[0].extension_kind().cta_revision(),
        Some(3)
    );

    // Sample 3: Multi-block EDID (Base + DisplayID 2.0 Extension)
    let mut displayid_edid = vec![0u8; 256];
    displayid_edid[..128].copy_from_slice(&edid_1080p);
    displayid_edid[126] = 1;
    let base_sum: u8 = displayid_edid[..127]
        .iter()
        .fold(0u8, |acc, &b| acc.wrapping_add(b));
    displayid_edid[127] = (0u8).wrapping_sub(base_sum);

    // Block 1: DisplayID 2.0 with 1 Detailed Timing block
    displayid_edid[128] = 0x70; // Tag: DisplayID
    displayid_edid[129] = 0x20; // Rev 2.0
    displayid_edid[130] = 23; // Payload length
    displayid_edid[131] = 0x02; // Primary use: generic
    displayid_edid[132] = 0x00; // Ext count
    displayid_edid[133..136].copy_from_slice(&[0x22, 0x00, 20]); // Type VII timing block
    displayid_edid[136..139].copy_from_slice(&59_999u32.to_le_bytes()[..3]);
    displayid_edid[139] = 0x80;
    displayid_edid[140..142].copy_from_slice(&1919u16.to_le_bytes());
    displayid_edid[142..144].copy_from_slice(&279u16.to_le_bytes());
    displayid_edid[144..146].copy_from_slice(&(87u16 | 0x8000).to_le_bytes());
    displayid_edid[146..148].copy_from_slice(&43u16.to_le_bytes());
    displayid_edid[148..150].copy_from_slice(&1079u16.to_le_bytes());
    displayid_edid[150..152].copy_from_slice(&44u16.to_le_bytes());
    displayid_edid[152..154].copy_from_slice(&(4u16 | 0x8000).to_le_bytes());
    displayid_edid[154..156].copy_from_slice(&5u16.to_le_bytes());
    // DisplayID section checksum at offset 128 + 5 + 23 = 156
    displayid_edid[156] = (0u8).wrapping_sub(
        displayid_edid[129..156]
            .iter()
            .fold(0u8, |acc, &b| acc.wrapping_add(b)),
    );
    let ext_sum: u8 = displayid_edid[128..255]
        .iter()
        .fold(0u8, |acc, &b| acc.wrapping_add(b));
    displayid_edid[255] = (0u8).wrapping_sub(ext_sum);

    let parsed_dispid =
        Edid::from_bytes(&displayid_edid).expect("DisplayID multi-block must parse");
    assert_eq!(parsed_dispid.to_bytes(), displayid_edid);
    assert_eq!(parsed_dispid.extensions.len(), 1);
    assert_eq!(
        parsed_dispid.extensions[0]
            .extension_kind()
            .display_id_version(),
        Some(0x20)
    );
    let dispid_header = parsed_dispid.extensions[0].display_id_header().unwrap();
    assert_eq!(dispid_header.payload_length, 23);
    let db = parsed_dispid.extensions[0]
        .display_id_data_blocks()
        .unwrap();
    assert_eq!(db.len(), 1);

    // Sample 4: Real-hardware-derived DisplayID 2.0 + CTA VRR combined EDID.
    // Source category: DisplayID 2.0 laptop panel (AUO33B7), values taken from a
    // public EDID dump (linuxhw/EDID, GPL-2.0, anonymous, no owner info).
    // License note: EDID is factual device metadata; no owner-identifying fields
    // are reproduced here. Expected: VRR 48-165 Hz from DisplayID, 48-144 Hz from
    // CTA Adaptive-Sync, Type VII 1920x1200@165.
    use edid_seria::{CtaDataBlock, DisplayIdDataBlock, EdidBlock};
    let vrr_cta = EdidBlock::from_cta_data_blocks(
        3,
        &[
            CtaDataBlock {
                tag: 7,
                payload: vec![0x1A, 0x01, 48, 144], // CTA Adaptive-Sync 48-144
            },
            CtaDataBlock {
                tag: 3,
                payload: vec![0xD8, 0x5D, 0xC4, 1, 0x78, 0xDC, 0x00, 0x00], // HDMI Forum
            },
        ],
    )
    .unwrap();
    let vrr_display = EdidBlock::from_display_id_data_blocks(
        0x20,
        2,
        0,
        &[DisplayIdDataBlock {
            tag: 0x25,
            revision: 0,
            payload: vec![0xED, 0xE2, 0x06, 0xED, 0xE2, 0x06, 48, 165, 0x80],
        }],
    )
    .unwrap();
    let mut vrr_base = EdidBlock::new_default();
    vrr_base.raw[126] = 2;
    vrr_base.update_checksum();
    let vrr_edid = Edid {
        base: vrr_base,
        extensions: vec![vrr_cta, vrr_display],
    };
    let caps = vrr_edid.display_capabilities();
    assert_eq!(caps.vrr_ranges.len(), 2);
    assert_eq!(caps.vrr_safe_intersection(), Some((48, 144)));
    assert!(!caps.has_vrr_conflict());
    // Byte-for-byte stability through reparse of the constructed EDID.
    let bytes = vrr_edid.to_bytes();
    let reparsed = Edid::from_bytes(&bytes).expect("constructed EDID reparses");
    assert_eq!(reparsed.to_bytes(), bytes);
}

#[test]
fn canonicalization_policy_is_deterministic_and_preserve_order_is_noop() {
    use edid_seria::{DisplayIdDataBlock, DisplayIdOrdering, EdidBlock};

    // Deliberately unsorted data blocks.
    let blocks = vec![
        DisplayIdDataBlock {
            tag: 0x24,
            revision: 0,
            payload: vec![0x00, 0x00, 0x01, 0x00, 0x01, 0x3B],
        },
        DisplayIdDataBlock {
            tag: 0x22,
            revision: 0,
            payload: vec![
                0xCC, 0x05, 0x00, 0x80, 0x7F, 0x07, 0x17, 0x01, 0x57, 0x80, 0x2B, 0x00, 0x37, 0x04,
                0x2C, 0x00, 0x03, 0x00, 0x04, 0x00,
            ],
        },
        DisplayIdDataBlock {
            tag: 0x25,
            revision: 0,
            payload: vec![0xED, 0xE2, 0x06, 0xED, 0xE2, 0x06, 48, 165, 0x80],
        },
    ];

    let source = EdidBlock::from_display_id_data_blocks(0x20, 2, 0, &blocks).unwrap();
    let source_bytes = source.as_bytes().to_vec();

    // PreserveSourceOrder is a no-op: bytes are unchanged.
    let mut preserved = source.clone();
    preserved
        .reorder_display_id_data_blocks(DisplayIdOrdering::PreserveSourceOrder)
        .unwrap();
    assert_eq!(preserved.as_bytes(), source_bytes);

    // Canonical ordering is deterministic and idempotent.
    let mut canonical = source.clone();
    canonical
        .reorder_display_id_data_blocks(DisplayIdOrdering::Canonical)
        .unwrap();
    let canonical_bytes = canonical.as_bytes().to_vec();
    // Canonical sorts by tag: 0x22 < 0x24 < 0x25.
    let ordered = canonical.display_id_data_blocks().unwrap();
    assert_eq!(ordered[0].tag, 0x22);
    assert_eq!(ordered[1].tag, 0x24);
    assert_eq!(ordered[2].tag, 0x25);

    // Re-applying canonical produces identical bytes (idempotent).
    let mut canonical_twice = canonical.clone();
    canonical_twice
        .reorder_display_id_data_blocks(DisplayIdOrdering::Canonical)
        .unwrap();
    assert_eq!(canonical_twice.as_bytes(), canonical_bytes);

    // A differently-ordered source canonicalizes to the same bytes.
    let mut reversed_blocks = blocks.clone();
    reversed_blocks.reverse();
    let reversed = EdidBlock::from_display_id_data_blocks(0x20, 2, 0, &reversed_blocks).unwrap();
    let mut reversed_canonical = reversed;
    reversed_canonical
        .reorder_display_id_data_blocks(DisplayIdOrdering::Canonical)
        .unwrap();
    assert_eq!(reversed_canonical.as_bytes(), canonical_bytes);
}

#[test]
fn malformed_edid_corpus_never_panics_and_reports_deterministic_errors() {
    // Random complete byte sequences must never panic.
    let mut state = 0xDEAD_BEEFu32;
    for _ in 0..256 {
        let mut bytes = [0u8; 128];
        for byte in &mut bytes {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            *byte = state as u8;
        }
        let _ = Edid::from_bytes(&bytes);
    }

    // A truncated base block (fewer than 128 bytes) is a deterministic length error.
    assert_eq!(
        Edid::from_bytes(&[0x00, 0xFF, 0xFF]),
        Err(edid_seria::EdidError::InvalidBlockSequenceLength { actual: 3 })
    );

    // A base block with a bad header is an InvalidHeader error.
    let mut bad_header = EdidBlock::new_default();
    bad_header.update_checksum();
    let mut bytes = bad_header.as_bytes().to_vec();
    bytes[7] = 0x01; // corrupt header signature
    assert!(matches!(
        Edid::from_bytes(&bytes),
        Err(edid_seria::EdidError::InvalidHeader)
    ));
}

#[test]
fn extension_validation_distinguishes_standalone_blocks_from_extension_slots() {
    use edid_seria::{EdidBlock, EdidError, serialize_timings};

    let extension_like_base = EdidBlock::new_default();
    assert_eq!(
        EdidBlock::from_bytes_checked(extension_like_base.as_bytes()),
        Ok(extension_like_base.clone())
    );
    assert_eq!(
        extension_like_base.validate_extension(),
        Err(EdidError::InvalidHeader)
    );

    let mut base = EdidBlock::new_default();
    base.raw[126] = 1;
    base.update_checksum();
    let mut complete = Vec::with_capacity(256);
    complete.extend_from_slice(base.as_bytes());
    complete.extend_from_slice(extension_like_base.as_bytes());

    assert_eq!(Edid::from_bytes(&complete), Err(EdidError::InvalidHeader));
    assert!(matches!(
        serialize_timings(Some(&complete), &[]),
        Err(edid_seria::SerializeError::InvalidExistingBlock {
            index: 1,
            source: EdidError::InvalidHeader,
        })
    ));
    assert!(matches!(
        edid_seria::serialize_resolutions_checked(Some(&complete), &[]),
        Err(edid_seria::SerializeError::InvalidExistingBlock {
            index: 1,
            source: EdidError::InvalidHeader,
        })
    ));
}

#[test]
fn extension_lifecycle_rejects_base_blocks_without_mutation() {
    use edid_seria::{EdidBlock, EdidError};

    let valid_extension = EdidBlock::from_cta_data_blocks(3, &[]).unwrap();
    let mut edid = Edid {
        base: EdidBlock::new_default(),
        extensions: vec![valid_extension],
    };
    edid.base.raw[126] = 1;
    edid.base.update_checksum();
    let before = edid.clone();
    let invalid_extension = EdidBlock::new_default();

    assert_eq!(
        edid.insert_extension(1, invalid_extension.clone()),
        Err(EdidError::InvalidHeader)
    );
    assert_eq!(edid, before);
    assert_eq!(
        edid.replace_extension(0, invalid_extension),
        Err(EdidError::InvalidHeader)
    );
    assert_eq!(edid, before);
    edid.extensions[0] = EdidBlock::new_default();
    assert_eq!(edid.validate(), Err(EdidError::InvalidHeader));
}

#[test]
fn extension_move_reorders_existing_indices_atomically() {
    use edid_seria::{CtaDataBlock, EdidError};

    let first = EdidBlock::from_cta_data_blocks(
        3,
        &[CtaDataBlock {
            tag: 2,
            payload: vec![16],
        }],
    )
    .unwrap();
    let second = EdidBlock::from_cta_data_blocks(
        3,
        &[CtaDataBlock {
            tag: 2,
            payload: vec![31],
        }],
    )
    .unwrap();
    let third = EdidBlock::from_cta_data_blocks(
        3,
        &[CtaDataBlock {
            tag: 2,
            payload: vec![34],
        }],
    )
    .unwrap();
    let mut edid = Edid {
        base: EdidBlock::new_default(),
        extensions: vec![first.clone(), second.clone(), third.clone()],
    };
    edid.base.raw[126] = 3;
    edid.base.update_checksum();
    let base_before = edid.base.clone();

    edid.move_extension(0, 2).unwrap();
    assert_eq!(
        edid.extensions,
        vec![second.clone(), third.clone(), first.clone()]
    );
    assert_eq!(edid.base, base_before);

    let before_invalid_source = edid.clone();
    assert_eq!(
        edid.move_extension(3, 0),
        Err(EdidError::ExtensionIndexOutOfRange { index: 3, count: 3 })
    );
    assert_eq!(edid, before_invalid_source);

    let before_invalid_target = edid.clone();
    assert_eq!(
        edid.move_extension(0, 3),
        Err(EdidError::ExtensionIndexOutOfRange { index: 3, count: 3 })
    );
    assert_eq!(edid, before_invalid_target);

    let serialized = edid.to_bytes_checked().unwrap();
    let reparsed = Edid::from_bytes(&serialized).unwrap();
    assert_eq!(reparsed, edid);
    assert_eq!(reparsed.base.raw[126], 3);
}

#[test]
fn dtd_and_metadata_property_roundtrips() {
    use edid_seria::{
        BaseMetadata, ChromaticityCoordinates, ChromaticityPoint, ColorManagementDescriptor,
        Cvt3ByteTimingEntry, CvtAspectRatio, CvtPreferredRate, CvtRangeSupport, CvtSupportedRates,
        DetailedTiming, EstablishedTiming, EstablishedTiming3, EstablishedTimings,
        EstablishedTimings3, MonitorDescriptor, RangeLimitsExtension, SecondaryGtfParameters,
        StandardTiming, StandardTimingAspectRatio, StandardTimingEntry,
    };

    // Property: BaseMetadata roundtrips cleanly on valid inputs
    let mut block = EdidBlock::new_default();
    let meta = BaseMetadata {
        manufacturer_id: String::from("ABC"),
        product_code: 0x1234,
        serial_number: 0x5678_9ABC,
        manufacture_week: 25,
        manufacture_year: 2024,
        input: 0x80,
        horizontal_size_cm: 60,
        vertical_size_cm: 34,
        gamma: Some(220),
        feature_flags: 0x0A,
    };
    block.set_metadata(&meta).unwrap();
    let read_back = block.metadata().unwrap();
    assert_eq!(read_back, meta);

    // Property: Chromaticity roundtrips with exact 10-bit values
    let chrom = ChromaticityCoordinates {
        red: ChromaticityPoint { x: 650, y: 340 },
        green: ChromaticityPoint { x: 300, y: 600 },
        blue: ChromaticityPoint { x: 150, y: 60 },
        white: ChromaticityPoint { x: 313, y: 329 },
    };
    block.set_chromaticity(&chrom).unwrap();
    let read_chrom = block.chromaticity().unwrap();
    assert_eq!(read_chrom, chrom);

    // Property: Established Timings bits are faithfully preserved
    let est = EstablishedTimings::from_raw([0x20, 0x08, 0x00]); // Mode640x480At60 and Mode1024x768At60
    block.set_established_timings(&est).unwrap();
    let read_est = block.established_timings().unwrap();
    assert_eq!(read_est, est);
    assert!(read_est.contains(EstablishedTiming::Mode640x480At60));
    assert!(read_est.contains(EstablishedTiming::Mode1024x768At60));
    assert!(!read_est.contains(EstablishedTiming::Mode800x600At60));

    // Property: Standard Timings roundtrip cleanly
    let std_timings = [
        StandardTimingEntry::Timing(StandardTiming {
            horizontal_pixels: 1920,
            aspect_ratio: StandardTimingAspectRatio::SixteenByNine,
            refresh_rate_hz: 60,
        }),
        StandardTimingEntry::Timing(StandardTiming {
            horizontal_pixels: 1280,
            aspect_ratio: StandardTimingAspectRatio::FiveByFour,
            refresh_rate_hz: 75,
        }),
        StandardTimingEntry::Unused,
        StandardTimingEntry::Unused,
        StandardTimingEntry::Unused,
        StandardTimingEntry::Unused,
        StandardTimingEntry::Unused,
        StandardTimingEntry::Unused,
    ];
    block.set_standard_timings(&std_timings).unwrap();
    let read_std = block.standard_timings().unwrap();
    assert_eq!(read_std, std_timings);
    let timing = DetailedTiming {
        h_active: 2560,
        v_active: 1440,
        h_front: 48,
        h_sync: 32,
        h_back: 80,
        v_front: 3,
        v_sync: 5,
        v_back: 33,
        h_border: 0,
        v_border: 0,
        pixel_clock_khz: 241700,
        h_pol: true,
        v_pol: false,
        v_rate: 60.0,
    };
    block.write_detailed_checked(0, &timing).unwrap();
    let decoded = block.read_detailed(0).unwrap();
    assert_eq!(decoded.h_active, timing.h_active);
    assert_eq!(decoded.v_active, timing.v_active);
    assert_eq!(decoded.pixel_clock_khz, timing.pixel_clock_khz);
    assert_eq!(decoded.h_pol, timing.h_pol);
    assert_eq!(decoded.v_pol, timing.v_pol);

    // Property: EstablishedTimings3 roundtrips cleanly
    let mut et3 = EstablishedTimings3::default();
    et3.set_timing(EstablishedTiming3::Res1920x1200_60HzRb, true);
    et3.set_timing(EstablishedTiming3::Res1680x1050_60Hz, true);
    let et3_desc = MonitorDescriptor::EstablishedTimings3(et3);
    block.set_monitor_descriptor(1, &et3_desc).unwrap();
    assert_eq!(block.monitor_descriptor(1).unwrap(), Some(et3_desc));

    // Property: Cvt3ByteTimings roundtrips cleanly
    let cvt_desc = MonitorDescriptor::Cvt3ByteTimings([
        Cvt3ByteTimingEntry::Active {
            addressable_lines: 1200,
            aspect_ratio: CvtAspectRatio::Ratio16x10,
            preferred_rate: CvtPreferredRate::Hz60Standard,
            supported_rates: CvtSupportedRates { raw: 0x09 },
        },
        Cvt3ByteTimingEntry::Unused,
        Cvt3ByteTimingEntry::Unused,
        Cvt3ByteTimingEntry::Unused,
    ]);
    block.set_monitor_descriptor(2, &cvt_desc).unwrap();
    assert_eq!(block.monitor_descriptor(2).unwrap(), Some(cvt_desc));

    // Property: ColorManagementDescriptor and RangeLimits with GTF/CVT extensions roundtrip
    let dcm_desc = MonitorDescriptor::ColorManagement(ColorManagementDescriptor {
        revision: 3,
        red_a3: 100,
        red_a2: 200,
        green_a3: 300,
        green_a2: 400,
        blue_a3: 500,
        blue_a2: 600,
    });
    block.set_monitor_descriptor(2, &dcm_desc).unwrap();
    assert_eq!(block.monitor_descriptor(2).unwrap(), Some(dcm_desc));
    let gtf_range = MonitorDescriptor::RangeLimits {
        min_vertical_hz: 50,
        max_vertical_hz: 120,
        min_horizontal_khz: 31,
        max_horizontal_khz: 135,
        max_pixel_clock_mhz: 300,
        extension: RangeLimitsExtension::SecondaryGtf(SecondaryGtfParameters {
            start_horizontal_frequency_khz: 80,
            parameter_c: 80,
            slope_m: 600,
            offset_k: 40,
            scaling_j: 20,
        }),
    };
    block.set_monitor_descriptor(3, &gtf_range).unwrap();
    assert_eq!(block.monitor_descriptor(3).unwrap(), Some(gtf_range));
    assert_eq!(block.validate(), Ok(()));

    let cvt_range = MonitorDescriptor::RangeLimits {
        min_vertical_hz: 48,
        max_vertical_hz: 165,
        min_horizontal_khz: 30,
        max_horizontal_khz: 250,
        max_pixel_clock_mhz: 650,
        extension: RangeLimitsExtension::Cvt(CvtRangeSupport {
            revision: 0x11,
            max_pixel_clock_precision: 0x10,
            max_active_pixels: 2560,
            supported_aspect_ratios: 0xC0,
            preferred_aspect_ratio_and_flags: 0x28,
            scaling_support: 0x00,
            preferred_vertical_rate_hz: 144,
        }),
    };
    block.set_monitor_descriptor(3, &cvt_range).unwrap();
    assert_eq!(block.monitor_descriptor(3).unwrap(), Some(cvt_range));
    assert_eq!(block.validate(), Ok(()));
}

#[test]
fn displayid_typed_encoder_roundtrips_view_and_bytes() {
    use edid_seria::{
        DisplayIdAspectRatio, DisplayIdDataBlockView, DisplayIdDetailedTiming,
        DisplayIdDynamicVideoTimingRange, DisplayIdInterfaceFeatures, DisplayIdStereo3d, EdidBlock,
    };
    let timing = DisplayIdDetailedTiming {
        pixel_clock_khz: 14_850,
        h_active: 1_920,
        h_blank: 280,
        h_sync_offset: 88,
        h_sync_width: 44,
        v_active: 1_080,
        v_blank: 45,
        v_sync_offset: 4,
        v_sync_width: 5,
        h_sync_positive: true,
        v_sync_positive: false,
        aspect_ratio: DisplayIdAspectRatio::OneToOne,
        interlaced: false,
        stereo_3d: DisplayIdStereo3d::Mono,
        preferred: true,
        ycbcr420: false,
    };
    let view = DisplayIdDataBlockView::DetailedTiming {
        timings: vec![timing],
    };
    let data_block = view.to_data_block_with_tag(0x03).unwrap();
    assert_eq!(
        data_block.encode().unwrap(),
        vec![
            0x03, 0x00, 20, 0xCC, 0x05, 0x00, 0x80, 0x7F, 0x07, 0x17, 0x01, 0x57, 0x80, 0x2B, 0x00,
            0x37, 0x04, 0x2C, 0x00, 0x03, 0x00, 0x04, 0x00,
        ]
    );

    let block = EdidBlock::from_display_id_data_blocks(0x20, 2, 0, &[data_block]).unwrap();
    let parsed = block.display_id_data_blocks().unwrap();
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].encode().unwrap(), block.raw[5..28].to_vec());
    assert_eq!(
        parsed[0].view().unwrap(),
        DisplayIdDataBlockView::DetailedTiming {
            timings: vec![timing],
        }
    );
    assert_eq!(
        block
            .as_bytes()
            .iter()
            .fold(0u8, |sum, &byte| sum.wrapping_add(byte)),
        0
    );

    // Test DisplayIdDynamicVideoTimingRange round-trip through encoder and EdidBlock
    let dynamic_range = DisplayIdDynamicVideoTimingRange {
        min_pixel_clock_khz: 100_000,
        max_pixel_clock_khz: 600_000,
        min_vfreq_hz: 48,
        max_vfreq_hz: 165,
        seamless_dynamic_video_timing: true,
        raw: vec![],
    };
    let range_view = DisplayIdDataBlockView::DynamicVideoTimingRange {
        range: dynamic_range.clone(),
    };
    let range_data_block = range_view.to_data_block().unwrap();
    assert_eq!(range_data_block.tag, 0x25);

    let range_edid_block =
        EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&range_data_block))
            .unwrap();
    let range_views = display_id_views(
        &range_edid_block,
        DisplayIdDataBlockKind::DynamicVideoTimingRange,
    )
    .unwrap();
    assert_eq!(range_views.len(), 1);
    let DisplayIdDataBlockView::DynamicVideoTimingRange { range } = &range_views[0] else {
        panic!("expected DynamicVideoTimingRange view");
    };
    assert_eq!(range.min_pixel_clock_khz, 100_000);
    assert_eq!(range.max_pixel_clock_khz, 600_000);
    assert_eq!(range.min_vfreq_hz, 48);
    assert_eq!(range.max_vfreq_hz, 165);
    assert!(range.seamless_dynamic_video_timing);
    assert!(
        display_id_views(&range_edid_block, DisplayIdDataBlockKind::DetailedTiming)
            .unwrap()
            .is_empty()
    );

    // Test DisplayIdInterfaceFeatures round-trip through encoder and EdidBlock
    let interface_features = DisplayIdInterfaceFeatures {
        color_depth_rgb: 0b0000_0110,
        color_depth_ycbcr444: 0b0000_0001,
        color_depth_ycbcr422: 0b0000_0010,
        color_depth_ycbcr420: 0b0000_0100,
        min_ycbcr420_pixel_rate: 2,
        audio_flags: 0xC0,
        colorspace_eotf_1: 0x44,
        colorspace_eotf_2: 0,
        additional_colorspace_count: 1,
        raw: vec![],
    };
    let features_view = DisplayIdDataBlockView::InterfaceFeatures {
        features: interface_features.clone(),
    };
    let features_data_block = features_view.to_data_block().unwrap();
    assert_eq!(features_data_block.tag, 0x26);

    let features_edid_block = EdidBlock::from_display_id_data_blocks(
        0x20,
        2,
        0,
        std::slice::from_ref(&features_data_block),
    )
    .unwrap();
    let parsed_features = display_id_views(
        &features_edid_block,
        DisplayIdDataBlockKind::InterfaceFeatures,
    )
    .unwrap();
    assert_eq!(parsed_features.len(), 1);
}

#[test]
fn display_id_type_ii_compressed_timing_roundtrips() {
    use edid_seria::{
        DisplayIdDataBlock, DisplayIdDataBlockView, DisplayIdStereo3d, DisplayIdType2Timing,
        ExtensionWriteError,
    };
    // 1920x1080, h_blank 280, h_fp 88, h_sw 40 (8-pixel granule), v_blank 45.
    let timing = DisplayIdType2Timing {
        pixel_clock_khz: 148_500,
        h_active: 1920,
        h_blank: 280,
        h_sync_offset: 88,
        h_sync_width: 40,
        v_active: 1080,
        v_blank: 45,
        v_sync_offset: 4,
        v_sync_width: 5,
        h_sync_positive: true,
        v_sync_positive: true,
        interlaced: false,
        stereo_3d: DisplayIdStereo3d::Mono,
        preferred: true,
    };
    let wire = vec![
        0x01, 0x3A, 0x00, 0x8C, 0xEF, 0x44, 0xA4, 0x37, 0x04, 0x2C, 0x34,
    ];
    let view = DisplayIdDataBlockView::Type2Timing {
        timings: vec![timing],
    };
    let block = view.to_data_block_with_tag(0x04).unwrap();
    assert_eq!(block.tag, 0x04);
    assert_eq!(block.payload, wire);
    assert_eq!(view.to_data_block().unwrap().tag, 0x04);
    let decoded = DisplayIdDataBlock {
        tag: 0x04,
        revision: 0,
        payload: wire,
    };
    assert_eq!(decoded.view().unwrap(), view);

    // Non-granule horizontal geometry and non-multiple-of-10 clocks are rejected.
    let mut bad = timing;
    bad.h_active = 1922;
    let bad_view = DisplayIdDataBlockView::Type2Timing { timings: vec![bad] };
    assert!(matches!(
        bad_view.to_data_block_with_tag(0x04),
        Err(ExtensionWriteError::InvalidDisplayIdTimingField {
            field: "h_active",
            ..
        })
    ));
    let mut bad_clock = timing;
    bad_clock.pixel_clock_khz = 148_501;
    let bad_clock_view = DisplayIdDataBlockView::Type2Timing {
        timings: vec![bad_clock],
    };
    assert!(matches!(
        bad_clock_view.to_data_block_with_tag(0x04),
        Err(ExtensionWriteError::InvalidDisplayIdPixelClock { .. })
    ));
    // Payload length must be a whole number of 11-byte entries.
    let truncated = DisplayIdDataBlock {
        tag: 0x04,
        revision: 0,
        payload: vec![0u8; 12],
    };
    assert!(truncated.view().is_err());
}

#[test]
fn display_id_type_iii_short_timing_roundtrips_and_expands_cvt() {
    use edid_seria::{
        DisplayIdAspectRatio, DisplayIdDataBlock, DisplayIdDataBlockView, DisplayIdType3Timing,
        ExtensionWriteError, TimingFormula, compute_cvt,
    };
    let timing = DisplayIdType3Timing {
        h_active: 1920,
        aspect_ratio: DisplayIdAspectRatio::SixteenToNine,
        cvt_formula: 1,
        refresh_hz: 60,
        interlaced: false,
        preferred: true,
    };
    assert!(timing.is_reduced_blanking());
    assert_eq!(timing.v_active(), Some(1080));
    assert_eq!(
        timing.to_detailed_timing(),
        compute_cvt(1920, 1080, 60.0, TimingFormula::CVTRB)
    );
    let wire = vec![0x94, 239, 59];
    let view = DisplayIdDataBlockView::Type3Timing {
        timings: vec![timing],
    };
    let block = view.to_data_block_with_tag(0x05).unwrap();
    assert_eq!(block.tag, 0x05);
    assert_eq!(block.payload, wire);
    let decoded = DisplayIdDataBlock {
        tag: 0x05,
        revision: 0,
        payload: wire,
    };
    assert_eq!(decoded.view().unwrap(), view);

    // Undefined aspect (code 8) decodes but derives no height; bytes round-trip.
    let undefined = DisplayIdDataBlock {
        tag: 0x05,
        revision: 0,
        payload: vec![0x98, 239, 59],
    };
    let undefined_view = undefined.view().unwrap();
    assert_eq!(
        undefined_view,
        DisplayIdDataBlockView::Type3Timing {
            timings: vec![DisplayIdType3Timing {
                aspect_ratio: DisplayIdAspectRatio::Calculated,
                ..timing
            }],
        }
    );
    if let DisplayIdDataBlockView::Type3Timing { timings } = &undefined_view {
        assert_eq!(timings[0].v_active(), None);
        assert_eq!(timings[0].to_detailed_timing(), None);
    }
    assert_eq!(
        undefined_view.to_data_block_with_tag(0x05).unwrap().payload,
        vec![0x98, 239, 59]
    );

    let mut bad = timing;
    bad.refresh_hz = 0;
    let bad_view = DisplayIdDataBlockView::Type3Timing { timings: vec![bad] };
    assert!(matches!(
        bad_view.to_data_block_with_tag(0x05),
        Err(ExtensionWriteError::InvalidDisplayIdTimingField {
            field: "refresh_hz",
            ..
        })
    ));
}

#[test]
fn display_id_type_v_short_timing_roundtrips() {
    use edid_seria::{
        DisplayIdDataBlock, DisplayIdDataBlockView, DisplayIdStereo3d, DisplayIdType5Timing,
        ExtensionWriteError,
    };
    // 1920x1080 @ 60 Hz, preferred, CVT-RB2 formula, reserved fields zero.
    let timing = DisplayIdType5Timing {
        h_active: 1920,
        v_active: 1080,
        v_refresh_hz: 60,
        formula: 0,
        ntsc_refresh: false,
        stereo_3d: DisplayIdStereo3d::Mono,
        preferred: true,
        reserved_bits: 0,
        reserved_byte: 0,
    };
    let wire = vec![0x80, 0x00, 0x7F, 0x07, 0x37, 0x04, 0x3B];
    let view = DisplayIdDataBlockView::Type5Timing {
        timings: vec![timing],
    };
    let block = view.to_data_block_with_tag(0x11).unwrap();
    assert_eq!(block.tag, 0x11);
    assert_eq!(block.payload, wire);
    assert_eq!(view.to_data_block().unwrap().tag, 0x11);
    let decoded = DisplayIdDataBlock {
        tag: 0x11,
        revision: 0,
        payload: wire,
    };
    assert_eq!(decoded.view().unwrap(), view);

    // Reserved option bits and byte 1 survive decode/encode unchanged, and the
    // optional flags decode from the same byte.
    let reserved = DisplayIdDataBlock {
        tag: 0x11,
        revision: 0,
        payload: vec![0xDD, 0xA5, 0x7F, 0x07, 0x37, 0x04, 0x3B],
    };
    let reserved_view = reserved.view().unwrap();
    let DisplayIdDataBlockView::Type5Timing { timings } = &reserved_view else {
        panic!("expected Type5Timing view");
    };
    assert_eq!(timings[0].reserved_bits, 3);
    assert_eq!(timings[0].reserved_byte, 0xA5);
    assert_eq!(timings[0].formula, 1);
    assert!(timings[0].ntsc_refresh);
    assert_eq!(timings[0].stereo_3d, DisplayIdStereo3d::UserAction);
    assert_eq!(
        reserved_view.to_data_block_with_tag(0x11).unwrap().payload,
        vec![0xDD, 0xA5, 0x7F, 0x07, 0x37, 0x04, 0x3B]
    );

    // Out-of-range fields and non-7-byte payloads are structured errors.
    let mut bad = timing;
    bad.v_refresh_hz = 0;
    let bad_view = DisplayIdDataBlockView::Type5Timing { timings: vec![bad] };
    assert!(matches!(
        bad_view.to_data_block_with_tag(0x11),
        Err(ExtensionWriteError::InvalidDisplayIdTimingField {
            field: "v_refresh_hz",
            ..
        })
    ));
    let truncated = DisplayIdDataBlock {
        tag: 0x11,
        revision: 0,
        payload: vec![0u8; 8],
    };
    assert!(matches!(
        truncated.view(),
        Err(
            edid_seria::ExtensionError::InvalidDisplayIdDataBlockLength {
                minimum: 7,
                multiple: 7,
                ..
            }
        )
    ));
}

#[test]
fn malformed_displayid_block_does_not_poison_other_kind_queries() {
    use edid_seria::{
        DisplayIdDataBlock, DisplayIdDataBlockView, DisplayIdStereo3d, DisplayIdType2Timing,
        DisplayIdType5Timing, EdidBlock, ExtensionError,
    };
    let type2_block = DisplayIdDataBlockView::Type2Timing {
        timings: vec![DisplayIdType2Timing {
            pixel_clock_khz: 148_500,
            h_active: 1920,
            h_blank: 280,
            h_sync_offset: 88,
            h_sync_width: 40,
            v_active: 1080,
            v_blank: 45,
            v_sync_offset: 4,
            v_sync_width: 5,
            h_sync_positive: true,
            v_sync_positive: true,
            interlaced: false,
            stereo_3d: DisplayIdStereo3d::Mono,
            preferred: true,
        }],
    }
    .to_data_block_with_tag(0x04)
    .unwrap();
    let malformed_type5 = DisplayIdDataBlock {
        tag: 0x11,
        revision: 0,
        payload: vec![0; 8],
    };
    let block = EdidBlock::from_display_id_data_blocks(0x20, 2, 0, &[type2_block, malformed_type5])
        .unwrap();

    // A malformed Type V block only breaks its own kind query.
    assert_eq!(
        display_id_views(&block, DisplayIdDataBlockKind::Type2Timing)
            .unwrap()
            .len(),
        1
    );
    assert!(
        display_id_views(&block, DisplayIdDataBlockKind::DetailedTiming)
            .unwrap()
            .is_empty()
    );
    assert!(
        display_id_views(&block, DisplayIdDataBlockKind::DynamicVideoTimingRange)
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        display_id_views(&block, DisplayIdDataBlockKind::Type5Timing),
        Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: 0x11,
            length: 8,
            minimum: 7,
            multiple: 7
        })
    ));

    // And the reverse: a malformed Type II block must not break Type V.
    let type5_block = DisplayIdDataBlockView::Type5Timing {
        timings: vec![DisplayIdType5Timing {
            h_active: 1920,
            v_active: 1080,
            v_refresh_hz: 60,
            formula: 0,
            ntsc_refresh: false,
            stereo_3d: DisplayIdStereo3d::Mono,
            preferred: true,
            reserved_bits: 0,
            reserved_byte: 0,
        }],
    }
    .to_data_block_with_tag(0x11)
    .unwrap();
    let malformed_type2 = DisplayIdDataBlock {
        tag: 0x04,
        revision: 0,
        payload: vec![0; 8],
    };
    let block = EdidBlock::from_display_id_data_blocks(0x20, 2, 0, &[type5_block, malformed_type2])
        .unwrap();
    assert_eq!(
        display_id_views(&block, DisplayIdDataBlockKind::Type5Timing)
            .unwrap()
            .len(),
        1
    );
    assert!(display_id_views(&block, DisplayIdDataBlockKind::Type2Timing).is_err());
}

#[test]
fn display_id_type_vi_detailed_timing_roundtrips_variable_entries() {
    use edid_seria::{
        DisplayIdDataBlock, DisplayIdDataBlockView, DisplayIdStereo3d, DisplayIdType6SizeInfo,
        DisplayIdType6Timing, EdidBlock,
    };
    let plain = DisplayIdType6Timing {
        pixel_clock_khz: 148_500,
        h_active: 1920,
        h_blank: 280,
        h_sync_offset: 88,
        h_sync_width: 44,
        v_active: 1080,
        v_blank: 45,
        v_sync_offset: 4,
        v_sync_width: 5,
        h_sync_positive: true,
        v_sync_positive: true,
        interlaced: false,
        stereo_3d: DisplayIdStereo3d::Mono,
        preferred: true,
        size_info: None,
    };
    let plain_wire = vec![
        0x13, 0x44, 0x82, 0x7F, 0x87, 0x37, 0x84, 0x17, 0x57, 0x01, 0x2B, 0x2C, 0x03, 0x04,
    ];
    let sized = DisplayIdType6Timing {
        size_info: Some(DisplayIdType6SizeInfo {
            aspect_multiplier_raw: 85,
            vertical_size_stored: 299,
            size_multiplier_minus1: 0,
        }),
        ..plain
    };
    let sized_wire = vec![
        0x13, 0x44, 0xC2, 0x7F, 0x87, 0x37, 0x84, 0x17, 0x57, 0x01, 0x2B, 0x2C, 0x03, 0x04, 0x55,
        0x2B, 0x01,
    ];
    assert_eq!(sized.size_info.unwrap().vertical_size_mm(), 300);
    assert_eq!(sized.size_info.unwrap().horizontal_size_mm(), 298);

    // Mixed 14/17-byte entries in one payload decode in order and re-encode exactly.
    let mut mixed_wire = plain_wire.clone();
    mixed_wire.extend_from_slice(&sized_wire);
    let block = DisplayIdDataBlock {
        tag: 0x13,
        revision: 0,
        payload: mixed_wire.clone(),
    };
    let view = block.view().unwrap();
    assert_eq!(
        view,
        DisplayIdDataBlockView::Type6Timing {
            timings: vec![plain, sized],
        }
    );
    assert_eq!(
        view.to_data_block_with_tag(0x13).unwrap().payload,
        mixed_wire
    );
    assert_eq!(view.to_data_block().unwrap().tag, 0x13);

    let edid_block = EdidBlock::from_display_id_data_blocks(
        0x20,
        2,
        0,
        &[DisplayIdDataBlock {
            tag: 0x13,
            revision: 0,
            payload: mixed_wire,
        }],
    )
    .unwrap();
    let type6_views = display_id_views(&edid_block, DisplayIdDataBlockKind::Type6Timing).unwrap();
    assert_eq!(type6_views.len(), 1);
    let DisplayIdDataBlockView::Type6Timing { timings } = &type6_views[0] else {
        panic!("expected Type6Timing view");
    };
    assert_eq!(timings.len(), 2);

    // A 17-byte entry truncated to 15 bytes is a structured error, not a panic.
    let truncated = DisplayIdDataBlock {
        tag: 0x13,
        revision: 0,
        payload: sized_wire[..15].to_vec(),
    };
    assert!(matches!(
        truncated.view(),
        Err(edid_seria::ExtensionError::InvalidDisplayIdDataBlockLength { minimum: 17, .. })
    ));
}

#[test]
fn display_id_type_ii_iii_vi_aggregate_into_capabilities() {
    use edid_seria::{
        DisplayIdAspectRatio, DisplayIdDataBlockView, DisplayIdStereo3d, DisplayIdType2Timing,
        DisplayIdType3Timing, DisplayIdType5Timing, DisplayIdType6Timing, Edid, EdidBlock,
    };
    let type2 = DisplayIdDataBlockView::Type2Timing {
        timings: vec![DisplayIdType2Timing {
            pixel_clock_khz: 148_500,
            h_active: 1920,
            h_blank: 280,
            h_sync_offset: 88,
            h_sync_width: 40,
            v_active: 1080,
            v_blank: 45,
            v_sync_offset: 4,
            v_sync_width: 5,
            h_sync_positive: true,
            v_sync_positive: true,
            interlaced: false,
            stereo_3d: DisplayIdStereo3d::Mono,
            preferred: true,
        }],
    }
    .to_data_block()
    .unwrap();
    let type3 = DisplayIdDataBlockView::Type3Timing {
        timings: vec![DisplayIdType3Timing {
            h_active: 1920,
            aspect_ratio: DisplayIdAspectRatio::SixteenToNine,
            cvt_formula: 1,
            refresh_hz: 60,
            interlaced: false,
            preferred: true,
        }],
    }
    .to_data_block()
    .unwrap();
    let type5 = DisplayIdDataBlockView::Type5Timing {
        timings: vec![DisplayIdType5Timing {
            h_active: 1920,
            v_active: 1080,
            v_refresh_hz: 60,
            formula: 0,
            ntsc_refresh: false,
            stereo_3d: DisplayIdStereo3d::Mono,
            preferred: true,
            reserved_bits: 0,
            reserved_byte: 0,
        }],
    }
    .to_data_block()
    .unwrap();
    let type6 = DisplayIdDataBlockView::Type6Timing {
        timings: vec![DisplayIdType6Timing {
            pixel_clock_khz: 148_500,
            h_active: 1920,
            h_blank: 280,
            h_sync_offset: 88,
            h_sync_width: 44,
            v_active: 1080,
            v_blank: 45,
            v_sync_offset: 4,
            v_sync_width: 5,
            h_sync_positive: true,
            v_sync_positive: true,
            interlaced: false,
            stereo_3d: DisplayIdStereo3d::Mono,
            preferred: true,
            size_info: None,
        }],
    }
    .to_data_block()
    .unwrap();
    let display_id =
        EdidBlock::from_display_id_data_blocks(0x20, 2, 0, &[type2, type3, type5, type6]).unwrap();
    let edid = Edid {
        base: EdidBlock::new_default(),
        extensions: vec![display_id],
    };
    let caps = edid.display_capabilities();
    assert!(
        caps.timings
            .iter()
            .any(|t| matches!(t.timing, edid_seria::DisplayTiming::DisplayIdType2(_)))
    );
    assert!(
        caps.timings
            .iter()
            .any(|t| matches!(t.timing, edid_seria::DisplayTiming::DisplayIdType3(_)))
    );
    assert!(
        caps.timings
            .iter()
            .any(|t| matches!(t.timing, edid_seria::DisplayTiming::DisplayIdType5(_)))
    );
    assert!(
        caps.timings
            .iter()
            .any(|t| matches!(t.timing, edid_seria::DisplayTiming::DisplayIdType6(_)))
    );
}

#[test]
fn displayid_type_vii_encoder_roundtrips_maximum_pixel_clock() {
    use edid_seria::{
        DisplayIdAspectRatio, DisplayIdDataBlockView, DisplayIdDetailedTiming, DisplayIdStereo3d,
        EdidBlock,
    };

    let timing = DisplayIdDetailedTiming {
        pixel_clock_khz: 16_777_216,
        h_active: 1,
        h_blank: 1,
        h_sync_offset: 1,
        h_sync_width: 1,
        v_active: 1,
        v_blank: 1,
        v_sync_offset: 1,
        v_sync_width: 1,
        h_sync_positive: false,
        v_sync_positive: false,
        aspect_ratio: DisplayIdAspectRatio::OneToOne,
        interlaced: false,
        stereo_3d: DisplayIdStereo3d::Mono,
        preferred: false,
        ycbcr420: false,
    };
    let view = DisplayIdDataBlockView::DetailedTiming {
        timings: vec![timing],
    };
    let data_block = view.to_data_block().unwrap();
    assert_eq!(data_block.tag, 0x22);
    assert_eq!(&data_block.payload[..3], &[0xFF, 0xFF, 0xFF][..]);

    let block =
        EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&data_block))
            .unwrap();
    let parsed = block.display_id_data_blocks().unwrap();
    assert_eq!(
        parsed[0].view().unwrap(),
        DisplayIdDataBlockView::DetailedTiming {
            timings: vec![timing],
        }
    );
    assert_eq!(
        block
            .as_bytes()
            .iter()
            .fold(0u8, |sum, &byte| sum.wrapping_add(byte)),
        0
    );
}

#[test]
fn displayid_ycbcr420_roundtrips_through_encode_and_decode() {
    use edid_seria::{
        DisplayIdAspectRatio, DisplayIdDataBlockView, DisplayIdDetailedTiming, DisplayIdStereo3d,
    };

    // A revision>=2 block sets byte 3 bit 7 to YCbCr 4:2:0, not "preferred".
    let timing = DisplayIdDetailedTiming {
        pixel_clock_khz: 14_850,
        h_active: 1_920,
        h_blank: 280,
        h_sync_offset: 4,
        h_sync_width: 44,
        v_active: 1_080,
        v_blank: 45,
        v_sync_offset: 4,
        v_sync_width: 5,
        h_sync_positive: true,
        v_sync_positive: false,
        aspect_ratio: DisplayIdAspectRatio::OneToOne,
        interlaced: false,
        stereo_3d: DisplayIdStereo3d::Mono,
        preferred: false,
        ycbcr420: true,
    };
    let view = DisplayIdDataBlockView::DetailedTiming {
        timings: vec![timing],
    };
    let block = view.to_data_block_with_tag(0x22).unwrap();
    // The encoder must carry a revision-2 block so bit 7 re-decodes as YCbCr 4:2:0.
    assert_eq!(block.revision, 2);
    assert_ne!(block.payload[3] & 0x80, 0);

    let decoded = block.view().unwrap();
    let DisplayIdDataBlockView::DetailedTiming { timings } = &decoded else {
        panic!("expected detailed timing view");
    };
    assert!(timings[0].ycbcr420);
    assert!(!timings[0].preferred);

    // A revision<2 (preferred) timing still emits a revision-0 block.
    let mut timing_preferred = timing;
    timing_preferred.ycbcr420 = false;
    timing_preferred.preferred = true;
    let block_preferred = DisplayIdDataBlockView::DetailedTiming {
        timings: vec![timing_preferred],
    }
    .to_data_block_with_tag(0x22)
    .unwrap();
    assert_eq!(block_preferred.revision, 0);
    let decoded_preferred = block_preferred.view().unwrap();
    let DisplayIdDataBlockView::DetailedTiming { timings } = &decoded_preferred else {
        panic!("expected detailed timing view");
    };
    assert!(timings[0].preferred);
    assert!(!timings[0].ycbcr420);
}

#[test]
fn displayid_typed_timing_encoder_rejects_empty_payload() {
    use edid_seria::{DisplayIdDataBlockView, ExtensionWriteError};

    let view = DisplayIdDataBlockView::DetailedTiming { timings: vec![] };
    assert!(matches!(
        view.to_data_block(),
        Err(ExtensionWriteError::DisplayIdPayloadTooShort {
            tag: 0x22,
            length: 0,
            minimum: 20,
        })
    ));
    assert!(matches!(
        view.to_data_block_with_tag(0x03),
        Err(ExtensionWriteError::DisplayIdPayloadTooShort {
            tag: 0x03,
            length: 0,
            minimum: 20,
        })
    ));
}

#[test]
fn displayid_oversized_typed_blocks_are_rejected_at_write_boundaries() {
    use edid_seria::{
        DisplayIdDataBlockView, DisplayIdDisplayParameters, DisplayIdProductIdentification,
        ExtensionWriteError,
    };

    let product = DisplayIdDataBlockView::ProductIdentification {
        product: DisplayIdProductIdentification {
            vendor_id: [0; 3],
            vendor_id_is_oui: false,
            product_code: 0,
            serial_number: 0,
            week_of_manufacture: 0,
            year: 2024,
            product_name: vec![0; 244],
            raw: vec![],
        },
    };
    let parameters = DisplayIdDisplayParameters {
        horizontal_image_size_mm: 0,
        vertical_image_size_mm: 0,
        horizontal_pixel_count: 0,
        vertical_pixel_count: 0,
        features: 0,
        primary_color_1: [0; 3],
        primary_color_2: [0; 3],
        primary_color_3: [0; 3],
        white_point: [0; 3],
        max_luminance_full: 0,
        max_luminance_10_percent: 0,
        min_luminance: 0,
        color_depth_and_technology: 0,
        gamma_eotf: 0,
        raw: vec![0; 256],
    };
    let display_parameters = DisplayIdDataBlockView::DisplayParameters { parameters };
    let unknown = DisplayIdDataBlockView::Unknown {
        tag: 0x55,
        payload: vec![0; 256],
    };
    for (view, tag) in [(product, 0x00), (display_parameters, 0x21), (unknown, 0x55)] {
        let block = view
            .to_data_block_with_tag(tag)
            .expect("typed view emits a raw block");
        assert_eq!(block.payload.len(), 256);
        assert!(matches!(
            block.encode(),
            Err(ExtensionWriteError::DisplayIdPayloadTooLong {
                length: 256,
                maximum: 255,
            })
        ));
        assert!(matches!(
            EdidBlock::from_display_id_data_blocks(0x20, 2, 0, &[block]),
            Err(ExtensionWriteError::DisplayIdPayloadTooLong {
                length: 259,
                maximum: 121,
            })
        ));
    }
}

#[test]
fn displayid_typed_raw_payloads_reject_lengths_above_extension_limit() {
    use edid_seria::{DisplayIdDataBlockView, DisplayIdProductIdentification, ExtensionWriteError};

    let product = DisplayIdDataBlockView::ProductIdentification {
        product: DisplayIdProductIdentification {
            vendor_id: [0; 3],
            vendor_id_is_oui: false,
            product_code: 0,
            serial_number: 0,
            week_of_manufacture: 0,
            year: 2024,
            product_name: vec![0; 110],
            raw: vec![],
        },
    };
    let product_block = product
        .to_data_block_with_tag(0x00)
        .expect("typed view emits a raw block");
    assert_eq!(product_block.payload.len(), 122);
    assert!(product_block.encode().is_ok());
    assert!(matches!(
        EdidBlock::from_display_id_data_blocks(0x20, 2, 0, &[product_block]),
        Err(ExtensionWriteError::DisplayIdPayloadTooLong {
            length: 125,
            maximum: 121,
        })
    ));
    let unknown = DisplayIdDataBlockView::Unknown {
        tag: 0x55,
        payload: vec![0; 122],
    };
    let unknown_block = unknown
        .to_data_block_with_tag(0x55)
        .expect("typed view emits a raw block");
    assert_eq!(unknown_block.payload.len(), 122);
    assert!(unknown_block.encode().is_ok());
    assert!(matches!(
        EdidBlock::from_display_id_data_blocks(0x20, 2, 0, &[unknown_block]),
        Err(ExtensionWriteError::DisplayIdPayloadTooLong {
            length: 125,
            maximum: 121,
        })
    ));
}

#[test]
fn cta_collection_writer_enforces_block_and_collection_limits_once() {
    use edid_seria::{CtaDataBlock, ExtensionWriteError};

    let invalid_both = CtaDataBlock {
        tag: 9,
        payload: vec![0; 32],
    };
    assert_eq!(
        invalid_both.encode(),
        Err(ExtensionWriteError::InvalidCtaTag { tag: 9 })
    );
    assert_eq!(
        EdidBlock::from_cta_data_blocks(3, std::slice::from_ref(&invalid_both)),
        Err(ExtensionWriteError::InvalidCtaTag { tag: 9 })
    );

    let payload_31 = CtaDataBlock {
        tag: 2,
        payload: vec![0; 31],
    };
    assert_eq!(payload_31.encode().unwrap().len(), 32);
    let payload_32 = CtaDataBlock {
        tag: 2,
        payload: vec![0; 32],
    };
    assert_eq!(
        payload_32.encode(),
        Err(ExtensionWriteError::CtaPayloadTooLong {
            length: 32,
            maximum: 31,
        })
    );
    assert_eq!(
        EdidBlock::from_cta_data_blocks(3, std::slice::from_ref(&payload_32)),
        Err(ExtensionWriteError::CtaPayloadTooLong {
            length: 32,
            maximum: 31,
        })
    );

    let fitting = vec![
        payload_31.clone(),
        payload_31.clone(),
        payload_31.clone(),
        CtaDataBlock {
            tag: 2,
            payload: vec![0; 26],
        },
    ];
    let block =
        EdidBlock::from_cta_data_blocks(3, &fitting).expect("123 data-block bytes fit exactly");
    assert_eq!(block.raw[2], 127);
    assert_eq!(block.cta_data_blocks().unwrap(), fitting);

    let mut too_long = fitting.clone();
    too_long[3].payload = vec![0; 27];
    assert_eq!(
        EdidBlock::from_cta_data_blocks(3, &too_long),
        Err(ExtensionWriteError::CtaDataBlocksTooLong {
            length: 124,
            maximum: 123,
        })
    );

    let timing = all_presets()[0].clone();
    assert_eq!(
        EdidBlock::from_cta_data_blocks_and_timings(3, &fitting, std::slice::from_ref(&timing)),
        Err(ExtensionWriteError::CtaDtdsTooLong {
            count: 1,
            maximum: 0,
        })
    );
}

#[test]
fn displayid_writers_enforce_block_and_collection_limits_once() {
    use edid_seria::{DisplayIdDataBlock, ExtensionWriteError};

    let encode_255 = DisplayIdDataBlock {
        tag: 0x55,
        revision: 0,
        payload: vec![0; 255],
    }
    .encode()
    .expect("255-byte payload fits the header length field");
    assert_eq!(encode_255.len(), 258);
    assert_eq!(encode_255[2], 255);

    let block_256 = DisplayIdDataBlock {
        tag: 0x55,
        revision: 0,
        payload: vec![0; 256],
    };
    assert_eq!(
        block_256.encode(),
        Err(ExtensionWriteError::DisplayIdPayloadTooLong {
            length: 256,
            maximum: 255,
        })
    );
    assert_eq!(
        EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&block_256)),
        Err(ExtensionWriteError::DisplayIdPayloadTooLong {
            length: 259,
            maximum: 121,
        })
    );

    for (payloads, fits) in [
        (vec![118usize], true),
        (vec![119], false),
        (vec![60, 55], true),
        (vec![60, 56], false),
    ] {
        let blocks: Vec<DisplayIdDataBlock> = payloads
            .iter()
            .map(|&length| DisplayIdDataBlock {
                tag: 0x55,
                revision: 1,
                payload: vec![0; length],
            })
            .collect();
        let total: usize = blocks.iter().map(|block| 3 + block.payload.len()).sum();
        match EdidBlock::from_display_id_data_blocks(0x20, 2, 0, &blocks) {
            Ok(block) => {
                assert!(fits);
                assert_eq!(block.raw[2] as usize, total);
                assert_eq!(block.display_id_data_blocks().unwrap(), blocks);
            }
            Err(error) => {
                assert!(!fits);
                assert_eq!(
                    error,
                    ExtensionWriteError::DisplayIdPayloadTooLong {
                        length: total,
                        maximum: 121,
                    }
                );
            }
        }
    }
}

#[test]
fn displayid_typed_timing_encoder_rejects_sync_offsets_that_overlap_polarity() {
    use edid_seria::{
        DisplayIdAspectRatio, DisplayIdDataBlockView, DisplayIdDetailedTiming, DisplayIdStereo3d,
        ExtensionWriteError,
    };

    let mut timing = DisplayIdDetailedTiming {
        pixel_clock_khz: 14_850,
        h_active: 1_920,
        h_blank: 280,
        h_sync_offset: 32_769,
        h_sync_width: 44,
        v_active: 1_080,
        v_blank: 45,
        v_sync_offset: 4,
        v_sync_width: 5,
        h_sync_positive: true,
        v_sync_positive: false,
        aspect_ratio: DisplayIdAspectRatio::OneToOne,
        interlaced: false,
        stereo_3d: DisplayIdStereo3d::Mono,
        preferred: true,
        ycbcr420: false,
    };
    let view = DisplayIdDataBlockView::DetailedTiming {
        timings: vec![timing],
    };
    assert!(matches!(
        view.to_data_block_with_tag(0x22),
        Err(ExtensionWriteError::InvalidDisplayIdTimingField {
            field: "h_sync_offset",
            value: 32_769,
            maximum: 32_768,
            ..
        })
    ));

    timing.h_sync_offset = 4;
    timing.v_sync_offset = 32_769;
    let view = DisplayIdDataBlockView::DetailedTiming {
        timings: vec![timing],
    };
    assert!(matches!(
        view.to_data_block_with_tag(0x22),
        Err(ExtensionWriteError::InvalidDisplayIdTimingField {
            field: "v_sync_offset",
            value: 32_769,
            maximum: 32_768,
            ..
        })
    ));
}

#[test]
fn cta_header_and_dtd_mutations_update_checksum_and_are_atomic_on_failure() {
    use edid_seria::{CtaDataBlock, EdidBlock};
    let mut block = EdidBlock::from_cta_data_blocks(
        3,
        &[CtaDataBlock {
            tag: 2,
            payload: vec![0x90],
        }],
    )
    .unwrap();
    let original_offset = block.cta_header().unwrap().dtd_offset;
    block.set_cta_capabilities(true, true, false, true).unwrap();
    let header = block.cta_header().unwrap();
    assert_eq!(header.revision, 3);
    assert_eq!(header.dtd_offset, original_offset);
    assert!(header.underscan);
    assert!(header.basic_audio);
    assert!(!header.ycbcr_444);
    assert!(header.ycbcr_422);
    assert_eq!(
        block
            .as_bytes()
            .iter()
            .fold(0u8, |sum, &byte| sum.wrapping_add(byte)),
        0
    );

    let timing = all_presets()[0].clone();
    block
        .replace_cta_detailed_timings(std::slice::from_ref(&timing))
        .unwrap();
    let decoded_timings = block.cta_detailed_timings().unwrap();
    assert_eq!(decoded_timings.len(), 1);
    assert_eq!(decoded_timings[0].h_active, timing.h_active);
    assert_eq!(decoded_timings[0].v_active, timing.v_active);
    assert_eq!(decoded_timings[0].pixel_clock_khz, timing.pixel_clock_khz);
    assert_eq!(
        block
            .as_bytes()
            .iter()
            .fold(0u8, |sum, &byte| sum.wrapping_add(byte)),
        0
    );

    let before_invalid_header = block.clone();
    let mut invalid_header = header;
    invalid_header.dtd_offset = invalid_header.dtd_offset.saturating_add(1);
    assert!(block.set_cta_header(invalid_header).is_err());
    assert_eq!(block, before_invalid_header);

    let before_too_many_dtds = block.clone();
    let too_many = vec![all_presets()[0].clone(); 7];
    assert!(block.replace_cta_detailed_timings(&too_many).is_err());
    assert_eq!(block, before_too_many_dtds);
}

#[test]
fn replace_cta_detailed_timings_treats_zero_offset_as_empty_data_collection() {
    let timing = all_presets()[0].clone();
    let mut block = EdidBlock::from_cta_data_blocks(3, &[]).unwrap();
    block.raw[2] = 0;
    block.update_checksum();

    let expected =
        EdidBlock::from_cta_data_blocks_and_timings(3, &[], std::slice::from_ref(&timing)).unwrap();
    block
        .replace_cta_detailed_timings(std::slice::from_ref(&timing))
        .unwrap();
    assert_eq!(block.as_bytes(), expected.as_bytes());
}

#[test]
fn replace_cta_detailed_timings_preserves_data_blocks_with_zero_offset() {
    use edid_seria::CtaDataBlock;

    let timing = all_presets()[0].clone();
    let data_block = CtaDataBlock {
        tag: 2,
        payload: vec![0x90],
    };
    let mut block = EdidBlock::from_cta_data_blocks(3, std::slice::from_ref(&data_block)).unwrap();
    block.raw[2] = 0;
    block.update_checksum();
    let original_data_block_bytes = block.raw[4..6].to_vec();

    assert_eq!(block.cta_data_blocks().unwrap(), vec![data_block.clone()]);
    block
        .replace_cta_detailed_timings(std::slice::from_ref(&timing))
        .unwrap();

    assert_eq!(&block.raw[4..6], original_data_block_bytes.as_slice());
    assert_eq!(block.cta_data_blocks().unwrap(), vec![data_block]);
    let decoded = block.cta_detailed_timings().unwrap();
    assert_eq!(decoded.len(), 1);
    assert_eq!(decoded[0].h_active, timing.h_active);
    assert_eq!(decoded[0].v_active, timing.v_active);
    assert_eq!(decoded[0].pixel_clock_khz, timing.pixel_clock_khz);
    assert_eq!(
        block
            .as_bytes()
            .iter()
            .fold(0u8, |sum, &byte| sum.wrapping_add(byte)),
        0
    );
}

#[test]
fn bounded_cta_collection_preserves_reserved_empty_block_through_dtd_replacement() {
    use edid_seria::{CtaDataBlock, EdidBlock};

    let reserved = CtaDataBlock {
        tag: 0,
        payload: Vec::new(),
    };
    let mut block = EdidBlock::from_cta_data_blocks(3, std::slice::from_ref(&reserved)).unwrap();

    assert_eq!(block.raw[2], 5);
    assert_eq!(block.raw[4], 0);
    let reparsed = EdidBlock::from_bytes_checked(block.as_bytes()).unwrap();
    assert_eq!(reparsed.cta_data_blocks().unwrap(), vec![reserved.clone()]);

    let timing = all_presets()[0].clone();
    block
        .replace_cta_detailed_timings(std::slice::from_ref(&timing))
        .unwrap();
    assert_eq!(block.cta_data_blocks().unwrap(), vec![reserved]);
    assert_eq!(block.raw[2], 5);
    assert_eq!(block.raw[4], 0);
    assert_eq!(
        block
            .as_bytes()
            .iter()
            .fold(0u8, |sum, &byte| sum.wrapping_add(byte)),
        0
    );
}

#[test]
fn set_cta_header_rejects_malformed_layout_without_mutation() {
    use edid_seria::{CtaDataBlock, CtaHeader, ExtensionWriteError};

    let mut block = EdidBlock::from_cta_data_blocks(
        3,
        &[CtaDataBlock {
            tag: 2,
            payload: vec![0x90],
        }],
    )
    .unwrap();
    block.raw[2] = 5;
    block.update_checksum();
    let before = block.as_bytes().to_vec();
    let error = block
        .set_cta_header(CtaHeader {
            revision: 3,
            dtd_offset: 5,
            native_dtd_count: 0,
            underscan: false,
            basic_audio: false,
            ycbcr_444: false,
            ycbcr_422: false,
        })
        .unwrap_err();
    assert!(matches!(
        error,
        ExtensionWriteError::InvalidCtaLayout { .. }
    ));
    assert_eq!(block.as_bytes(), before);
}

#[test]
fn set_cta_header_rejects_native_count_above_populated_dtds_without_mutation() {
    use edid_seria::{CtaHeader, ExtensionWriteError};

    let timing = all_presets()[0].clone();
    let mut block =
        EdidBlock::from_cta_data_blocks_and_timings(3, &[], std::slice::from_ref(&timing)).unwrap();
    let before = block.as_bytes().to_vec();
    let error = block
        .set_cta_header(CtaHeader {
            revision: 3,
            dtd_offset: 4,
            native_dtd_count: 2,
            underscan: false,
            basic_audio: false,
            ycbcr_444: false,
            ycbcr_422: false,
        })
        .unwrap_err();
    assert!(matches!(
        error,
        ExtensionWriteError::CtaDtdsTooLong {
            count: 2,
            maximum: 1,
        }
    ));
    assert_eq!(block.as_bytes(), before);
}

#[test]
fn malformed_cta_mutation_errors_are_not_reported_as_not_cta() {
    use edid_seria::{CtaDataBlock, ExtensionWriteError};

    let mut block = EdidBlock::from_cta_data_blocks(
        3,
        &[CtaDataBlock {
            tag: 2,
            payload: vec![0x90],
        }],
    )
    .unwrap();
    block.raw[2] = 5;
    block.update_checksum();
    let error = block
        .set_cta_capabilities(true, false, false, false)
        .unwrap_err();
    assert!(matches!(
        error,
        ExtensionWriteError::InvalidCtaLayout { .. }
    ));

    let before = block.as_bytes().to_vec();
    let timing = all_presets()[0].clone();
    let replace_error = block
        .replace_cta_detailed_timings(std::slice::from_ref(&timing))
        .unwrap_err();
    assert!(matches!(
        replace_error,
        ExtensionWriteError::InvalidCtaLayout { .. }
    ));
    assert_eq!(block.as_bytes(), before);
}

#[test]
fn high_level_extended_serialization_overflow_to_cta_and_displayid_e2e() {
    use edid_seria::{
        Edid, ExtensionPolicy, ResolutionSpec, SerializeOptions, TimingKind,
        serialize_resolutions_extended,
    };

    // 5 standard DTDs (4 Base, 1 CTA overflow) + 1 CVT-RB2 144Hz timing (DisplayID)
    let specs = vec![
        ResolutionSpec {
            width: 1920,
            height: 1080,
            refresh: 60.0,
            kind: TimingKind::Hdtv,
        },
        ResolutionSpec {
            width: 1280,
            height: 720,
            refresh: 60.0,
            kind: TimingKind::Hdtv,
        },
        ResolutionSpec {
            width: 800,
            height: 600,
            refresh: 60.0,
            kind: TimingKind::Pc,
        },
        ResolutionSpec {
            width: 640,
            height: 480,
            refresh: 60.0,
            kind: TimingKind::Pc,
        },
        ResolutionSpec {
            width: 1024,
            height: 768,
            refresh: 60.0,
            kind: TimingKind::Pc,
        },
        ResolutionSpec {
            width: 2560,
            height: 1440,
            refresh: 144.0,
            kind: TimingKind::Pc,
        },
    ];

    let options = SerializeOptions {
        extension_policy: ExtensionPolicy::Auto,
        ..Default::default()
    };

    let serialized = serialize_resolutions_extended(None, &specs, &options)
        .expect("Extended serialization must succeed");

    assert_eq!(serialized.written, 6);
    assert_eq!(serialized.skipped, 0);
    assert_eq!(serialized.bytes.len(), 3 * 128);

    // Parse full multi-block EDID structure
    let edid =
        Edid::from_bytes(&serialized.bytes).expect("Serialized multi-block EDID must be valid");
    assert_eq!(edid.extensions.len(), 2);
    assert_eq!(edid.base.validate(), Ok(()));

    // Check Extension 1: CTA-861
    let ext1 = &edid.extensions[0];
    assert_eq!(ext1.extension_kind().cta_revision(), Some(3));
    let cta_dtds = ext1.cta_detailed_timings().expect("CTA DTDs must parse");
    assert_eq!(cta_dtds.len(), 1);
    assert_eq!(cta_dtds[0].h_active, 1024);
    assert_eq!(cta_dtds[0].v_active, 768);

    // Check Extension 2: DisplayID 2.0
    let ext2 = &edid.extensions[1];
    assert_eq!(ext2.extension_kind().display_id_version(), Some(0x20));
    let did_blocks = ext2
        .display_id_data_blocks()
        .expect("DisplayID blocks must parse");
    assert_eq!(did_blocks.len(), 1);
    match did_blocks[0].view().expect("DisplayID view must parse") {
        edid_seria::DisplayIdDataBlockView::DetailedTiming { timings } => {
            assert_eq!(timings.len(), 1);
            assert_eq!(timings[0].h_active, 2560);
            assert_eq!(timings[0].v_active, 1440);
            assert_eq!(timings[0].v_sync_offset, 89);
        }
        other => panic!("expected DetailedTiming block, got {:?}", other),
    }
}

#[test]
fn high_level_extended_serialization_preserves_existing_extensions_e2e() {
    use edid_seria::{
        CtaDataBlock, Edid, EdidBlock, ExtensionPolicy, ResolutionSpec, SerializeOptions,
        TimingKind, serialize_resolutions_extended,
    };

    // Create an existing EDID with 1 CTA extension block holding an Audio block
    let mut existing_bytes = vec![0u8; 256];
    let base = EdidBlock::new_default();
    existing_bytes[..128].copy_from_slice(base.as_bytes());
    existing_bytes[126] = 1;
    let base_sum: u8 = existing_bytes[..127]
        .iter()
        .fold(0u8, |acc, &b| acc.wrapping_add(b));
    existing_bytes[127] = (0u8).wrapping_sub(base_sum);

    let cta_block = EdidBlock::from_cta_data_blocks(
        3,
        &[CtaDataBlock {
            tag: 1, // Audio Data Block
            payload: vec![0x09, 0x07, 0x07],
        }],
    )
    .unwrap();
    existing_bytes[128..256].copy_from_slice(cta_block.as_bytes());

    // Request an extreme timing (2560x1440@144Hz) that requires DisplayID
    let specs = vec![ResolutionSpec {
        width: 2560,
        height: 1440,
        refresh: 144.0,
        kind: TimingKind::Pc,
    }];

    let options = SerializeOptions {
        extension_policy: ExtensionPolicy::Auto,
        preserve_existing_extensions: true,
        ..Default::default()
    };

    let out = serialize_resolutions_extended(Some(&existing_bytes), &specs, &options).unwrap();
    assert_eq!(out.written, 1);
    assert_eq!(out.bytes.len(), 3 * 128);

    let edid = Edid::from_bytes(&out.bytes).unwrap();
    assert_eq!(edid.extensions.len(), 2);

    // Existing CTA audio block must be intact
    let cta_ext = &edid.extensions[0];
    assert_eq!(cta_ext.extension_kind().cta_revision(), Some(3));
    let cta_blocks = cta_ext.cta_data_blocks().unwrap();
    assert_eq!(cta_blocks.len(), 1);
    assert_eq!(cta_blocks[0].tag, 1);
    assert_eq!(cta_blocks[0].payload, vec![0x09, 0x07, 0x07]);

    // New DisplayID extension block must follow
    let did_ext = &edid.extensions[1];
    assert_eq!(did_ext.extension_kind().display_id_version(), Some(0x20));
}

#[test]
fn display_id_scan_preserves_order_aliases_and_isolates_malformed_blocks() {
    use edid_seria::{DisplayIdDataBlock, EdidBlock, ExtensionError};

    let vendor_2x = DisplayIdDataBlock {
        tag: 0x7E,
        revision: 0,
        payload: vec![0x00, 0x10, 0xFA, 0x01],
    };
    let malformed_type5 = DisplayIdDataBlock {
        tag: 0x11,
        revision: 0,
        payload: vec![0; 8],
    };
    let vendor_1x = DisplayIdDataBlock {
        tag: 0x7F,
        revision: 0,
        payload: vec![0x3A, 0x02, 0x92],
    };
    let block = EdidBlock::from_display_id_data_blocks(
        0x20,
        2,
        0,
        &[
            vendor_2x.clone(),
            malformed_type5.clone(),
            vendor_1x.clone(),
        ],
    )
    .unwrap();

    let scan = block.display_id_scan().unwrap();
    assert_eq!(scan.blocks().len(), 3);
    assert_eq!(scan.blocks()[0], vendor_2x);
    assert_eq!(scan.blocks()[1], malformed_type5);
    assert_eq!(scan.blocks()[2], vendor_1x);

    // Both 1.x/2.x alias tags match the same kind, in source order.
    let views = scan.views(DisplayIdDataBlockKind::VendorSpecific).unwrap();
    assert_eq!(views.len(), 2);
    let DisplayIdDataBlockView::VendorSpecific { vendor: first } = &views[0] else {
        panic!("expected VendorSpecific view");
    };
    let DisplayIdDataBlockView::VendorSpecific { vendor: second } = &views[1] else {
        panic!("expected VendorSpecific view");
    };
    assert_eq!(first.oui, [0x00, 0x10, 0xFA]);
    assert_eq!(first.payload, vec![0x01]);
    assert_eq!(second.oui, [0x3A, 0x02, 0x92]);
    assert!(second.payload.is_empty());

    // A malformed non-matching block is not decoded by other kind queries.
    assert!(
        scan.views(DisplayIdDataBlockKind::Type2Timing)
            .unwrap()
            .is_empty()
    );
    // Querying the malformed block's own kind returns its decode error.
    assert!(matches!(
        scan.views(DisplayIdDataBlockKind::Type5Timing),
        Err(ExtensionError::InvalidDisplayIdDataBlockLength { tag: 0x11, .. })
    ));

    let mut plain = EdidBlock::new_default();
    plain.raw[0] = 0x00;
    assert!(matches!(
        plain.display_id_scan(),
        Err(ExtensionError::NotDisplayId)
    ));
}

#[test]
fn cta_scan_preserves_order_isolates_malformed_kinds_and_constructs() {
    use edid_seria::{
        CtaDataBlock, CtaDataBlockKind, CtaDataBlockView, CtaExtendedDataBlockView, EdidBlock,
        ExtensionError,
    };

    let video_a = CtaDataBlock {
        tag: 2,
        payload: vec![16],
    };
    let malformed_vfp = CtaDataBlock {
        tag: 7,
        payload: vec![0x0D],
    };
    let video_b = CtaDataBlock {
        tag: 2,
        payload: vec![0x80 | 32],
    };
    let adaptive = CtaDataBlock {
        tag: 7,
        payload: vec![0x1A, 0x01, 48, 144],
    };
    let block = EdidBlock::from_cta_data_blocks(
        3,
        &[
            video_a.clone(),
            malformed_vfp.clone(),
            video_b.clone(),
            adaptive,
        ],
    )
    .unwrap();

    let scan = block.cta_scan().unwrap();
    assert_eq!(scan.blocks().len(), 4);
    assert_eq!(scan.blocks()[0], video_a);
    assert_eq!(scan.blocks()[1], malformed_vfp);
    assert_eq!(scan.blocks()[2], video_b);

    // Source order and duplicate-kind blocks are preserved.
    let videos = scan.views(CtaDataBlockKind::Video).unwrap();
    assert_eq!(videos.len(), 2);
    let CtaDataBlockView::Video { modes: first } = &videos[0] else {
        panic!("expected Video view");
    };
    let CtaDataBlockView::Video { modes: second } = &videos[1] else {
        panic!("expected Video view");
    };
    assert_eq!(first[0].vic, 16);
    assert!(!first[0].native);
    assert_eq!(second[0].vic, 32);
    assert!(second[0].native);

    // A malformed extended block only breaks its own kind query.
    assert!(matches!(
        scan.views(CtaDataBlockKind::VideoFormatPreference),
        Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: 0x0D,
            ..
        })
    ));
    let adaptive_views = scan.views(CtaDataBlockKind::AdaptiveSync).unwrap();
    assert_eq!(adaptive_views.len(), 1);
    let CtaDataBlockView::Extended(CtaExtendedDataBlockView::AdaptiveSync(sync)) =
        &adaptive_views[0]
    else {
        panic!("expected AdaptiveSync view");
    };
    assert_eq!((sync.min_refresh_hz, sync.max_refresh_hz), (48, 144));

    let mut plain = EdidBlock::new_default();
    plain.raw[0] = 0x00;
    assert!(matches!(plain.cta_scan(), Err(ExtensionError::NotCta861)));
    let mut truncated = EdidBlock::new_default();
    truncated.raw[0] = 0x02;
    truncated.raw[2] = 6;
    truncated.raw[4] = (1 << 5) | 3;
    truncated.update_checksum();
    assert!(matches!(
        truncated.cta_scan(),
        Err(ExtensionError::TruncatedDataBlock { .. })
    ));
}

#[test]
fn data_block_kind_all_lists_are_unique_and_complete() {
    use std::collections::HashSet;

    let display_id: HashSet<_> = DisplayIdDataBlockKind::ALL.iter().copied().collect();
    assert_eq!(DisplayIdDataBlockKind::ALL.len(), 30);
    assert_eq!(display_id.len(), 30);

    let cta: HashSet<_> = CtaDataBlockKind::ALL.iter().copied().collect();
    assert_eq!(CtaDataBlockKind::ALL.len(), 26);
    assert_eq!(cta.len(), 26);
}
