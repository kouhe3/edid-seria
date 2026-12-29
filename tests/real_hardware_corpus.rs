//! Real-hardware EDID regression corpus.
//!
//! Each fixture is a raw EDID sequence captured from a real display; source and
//! provenance are recorded in `tests/fixtures/README.md`. The expectations
//! below are the observable behaviour that the crate must keep for those
//! samples: lossless parse/serialize, typed DisplayID coverage, and aggregated
//! capabilities.

use std::path::PathBuf;

use edid_seria::{
    CtaAudioDescriptor, CtaDataBlockKind, CtaDataBlockView, CtaDolbyVisionChromaticity,
    CtaDolbyVisionInterface, CtaDolbyVisionVsvdb, CtaExtendedDataBlockView, CtaHdmiAudio3dLayout,
    CtaHdmiAudio3dSpeakerAllocation, CtaSpeakerAllocation, CtaVendorSpecificAudioBlock,
    CtaVendorSpecificVideoBlock, CtaVideoFormatPreferenceReference, DigitalBitDepth,
    DigitalInterface, DisplayIdColorPoint, DisplayIdColorPrimaries, DisplayIdContentProtection,
    DisplayIdDataBlockKind, DisplayIdDataBlockView, DisplayIdInterfaceType,
    DisplayIdSpreadSpectrum, DisplayTiming, Edid, EdidError, FeatureColorSupport,
    VideoInputDefinition, serialize_resolutions, serialize_resolutions_checked,
};

fn display_id_views(
    block: &edid_seria::EdidBlock,
    kind: DisplayIdDataBlockKind,
) -> Result<Vec<DisplayIdDataBlockView>, edid_seria::ExtensionError> {
    block.display_id_scan()?.views(kind)
}

fn cta_views(
    block: &edid_seria::EdidBlock,
    kind: CtaDataBlockKind,
) -> Result<Vec<CtaDataBlockView>, edid_seria::ExtensionError> {
    block.cta_scan()?.views(kind)
}

struct Case {
    file: &'static str,
    extension_blocks: usize,
    display_id_tags: &'static [u8],
    resolutions: &'static [(u32, u32)],
    timings: usize,
    vrr_ranges: &'static [(u16, u16)],
    /// HDMI Forum EEODB count, when the base count is the legacy override form.
    eeodb: Option<u8>,
}

const CORPUS: &[Case] = &[
    Case {
        file: "local-boe-boe0a2d.bin",
        extension_blocks: 1,
        display_id_tags: &[0x03],
        resolutions: &[(2560, 1440)],
        timings: 3,
        vrr_ranges: &[],
        eeodb: None,
    },
    Case {
        file: "linuxhw-mi-xmi27b4-47e309ecf78b.bin",
        extension_blocks: 2,
        display_id_tags: &[],
        resolutions: &[(3840, 2160), (2560, 1440), (1920, 1080)],
        timings: 10,
        vrr_ranges: &[(48, 160), (48, 160)],
        eeodb: Some(2),
    },
    Case {
        file: "linuxhw-sdc4206-d31d4b48498f.bin",
        extension_blocks: 2,
        display_id_tags: &[0x20, 0x22, 0x2B, 0x2E],
        resolutions: &[(2880, 1800)],
        timings: 2,
        vrr_ranges: &[(30, 60), (30, 120), (30, 120)],
        eeodb: None,
    },
    Case {
        file: "linuxhw-boe-boe0c67-bb0bd7a62b1e.bin",
        extension_blocks: 1,
        display_id_tags: &[0x25, 0x81],
        resolutions: &[(1920, 1200)],
        timings: 2,
        vrr_ranges: &[(40, 60)],
        eeodb: None,
    },
    Case {
        file: "linuxhw-rht1234-231597bdcc8a.bin",
        extension_blocks: 2,
        display_id_tags: &[0x03],
        resolutions: &[(3840, 2160)],
        timings: 1,
        vrr_ranges: &[],
        eeodb: None,
    },
    Case {
        file: "linuxhw-lgd07ab-850201125827.bin",
        extension_blocks: 1,
        display_id_tags: &[0x20, 0x22],
        resolutions: &[(2880, 1920)],
        timings: 3,
        vrr_ranges: &[],
        eeodb: None,
    },
    Case {
        file: "linuxhw-vsp0ace-bbd85289d441.bin",
        extension_blocks: 2,
        display_id_tags: &[0x03, 0x07],
        resolutions: &[(2560, 1440), (1920, 1080)],
        timings: 10,
        vrr_ranges: &[(48, 165)],
        eeodb: None,
    },
    Case {
        file: "linuxhw-same035-ba65699a0a35.bin",
        extension_blocks: 2,
        display_id_tags: &[0x2A],
        resolutions: &[(3840, 2160), (2560, 1440), (1920, 1080)],
        timings: 7,
        vrr_ranges: &[(48, 240)],
        eeodb: None,
    },
    Case {
        file: "linuxhw-apple-appae3a-13c3057226b7.bin",
        extension_blocks: 2,
        display_id_tags: &[0x29, 0x01, 0x7F, 0x12, 0x7E, 0x7E],
        resolutions: &[(2560, 2880)],
        timings: 1,
        vrr_ranges: &[],
        eeodb: None,
    },
    Case {
        file: "linuxhw-asus-aus25b5-1d0b109a50e2.bin",
        extension_blocks: 2,
        display_id_tags: &[0x0F, 0x02, 0x03],
        resolutions: &[(1920, 1080)],
        timings: 6,
        vrr_ranges: &[],
        eeodb: None,
    },
    Case {
        file: "linuxhw-vizio-viz1018-b975628ca28e.bin",
        extension_blocks: 1,
        display_id_tags: &[],
        resolutions: &[(3840, 2160), (1920, 1080)],
        timings: 2,
        vrr_ranges: &[],
        eeodb: None,
    },
    Case {
        file: "linuxhw-goldstar-gsm0001-549a07eb853a.bin",
        extension_blocks: 1,
        display_id_tags: &[],
        resolutions: &[(3840, 2160), (1920, 1080), (1360, 768)],
        timings: 3,
        vrr_ranges: &[],
        eeodb: None,
    },
    Case {
        file: "linuxhw-dell-dela246-4f303139cf4f.bin",
        extension_blocks: 2,
        display_id_tags: &[0x03],
        resolutions: &[
            (3840, 2160),
            (1920, 1080),
            (2560, 1440),
            (2560, 1440),
            (3840, 2160),
            (2560, 1440),
        ],
        timings: 6,
        vrr_ranges: &[],
        eeodb: None,
    },
    Case {
        file: "linuxhw-denon-don0046-3d23e2577321.bin",
        extension_blocks: 1,
        display_id_tags: &[],
        resolutions: &[(3840, 2160), (1920, 1080)],
        timings: 2,
        vrr_ranges: &[],
        eeodb: None,
    },
    Case {
        file: "linuxhw-hitachi-hec0000-1d0eb12f2abc.bin",
        extension_blocks: 1,
        display_id_tags: &[],
        resolutions: &[(3840, 2160), (1360, 768)],
        timings: 3,
        vrr_ranges: &[],
        eeodb: None,
    },
    Case {
        file: "linuxhw-vizio-viz1044-04b1736297f0.bin",
        extension_blocks: 1,
        display_id_tags: &[],
        resolutions: &[(1920, 1080), (1366, 768), (1360, 768), (720, 480)],
        timings: 4,
        vrr_ranges: &[(40, 60)],
        eeodb: None,
    },
    Case {
        file: "linuxhw-philips-phl0000-2e1586318014.bin",
        extension_blocks: 1,
        display_id_tags: &[],
        resolutions: &[(3840, 2160), (1920, 1080), (720, 480)],
        timings: 4,
        vrr_ranges: &[],
        eeodb: None,
    },
    Case {
        file: "linuxhw-tcl-tcl5655-1723ff2dc6d1.bin",
        extension_blocks: 1,
        display_id_tags: &[],
        resolutions: &[(1920, 1080), (1366, 768), (1280, 720)],
        timings: 4,
        vrr_ranges: &[],
        eeodb: None,
    },
];

fn load(file: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(file);
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

#[test]
fn real_hardware_corpus_parses_roundtrips_and_matches_capabilities() {
    assert!(!CORPUS.is_empty());
    for case in CORPUS {
        let bytes = load(case.file);
        assert_eq!(bytes.len() % 128, 0, "{}", case.file);
        assert_eq!(
            bytes[..8],
            [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00],
            "{}",
            case.file
        );

        let edid = Edid::from_bytes(&bytes).unwrap_or_else(|e| panic!("{}: {e:?}", case.file));
        assert_eq!(
            edid.extensions.len(),
            case.extension_blocks,
            "{}",
            case.file
        );
        assert_eq!(edid.to_bytes(), bytes, "{}", case.file);
        assert_eq!(edid.to_bytes_checked().unwrap(), bytes, "{}", case.file);
        edid.validate()
            .unwrap_or_else(|e| panic!("{}: {e:?}", case.file));

        let mut tags = Vec::new();
        for extension in &edid.extensions {
            if let Ok(blocks) = extension.display_id_data_blocks() {
                tags.extend(blocks.iter().map(|block| block.tag));
            }
        }
        assert_eq!(tags, case.display_id_tags, "{}", case.file);

        let caps = edid.display_capabilities();
        assert_eq!(caps.timings.len(), case.timings, "{}", case.file);
        let resolutions: Vec<(u32, u32)> = caps
            .timings
            .iter()
            .filter_map(|timing| match &timing.timing {
                DisplayTiming::Detailed(timing) => Some((timing.h_active, timing.v_active)),
                DisplayTiming::DisplayIdDetailed(timing) => {
                    Some((timing.h_active, timing.v_active))
                }
                DisplayTiming::TypeX(timing) => Some((timing.h_active, timing.v_active)),
                _ => None,
            })
            .collect();
        for expected in case.resolutions {
            assert!(
                resolutions.contains(expected),
                "{}: missing resolution {expected:?} in {resolutions:?}",
                case.file
            );
        }
        let mut vrr: Vec<(u16, u16)> = caps
            .vrr_ranges
            .iter()
            .map(|range| (range.min_hz, range.max_hz))
            .collect();
        vrr.sort_unstable();
        assert_eq!(vrr, case.vrr_ranges, "{}", case.file);

        match case.eeodb {
            Some(count) => {
                assert_eq!(edid.base.raw[126], 1, "{}", case.file);
                assert_eq!(
                    edid.extensions[0].cta_hdmi_forum_extension_count(),
                    Some(count),
                    "{}",
                    case.file
                );
            }
            None => assert!(
                edid.extensions
                    .iter()
                    .all(|extension| extension.cta_hdmi_forum_extension_count().is_none()),
                "{}: unexpected EEODB",
                case.file
            ),
        }
    }
}

#[test]
fn local_base_input_and_feature_support_are_typed() {
    let bytes = load("local-boe-boe0a2d.bin");
    let edid = Edid::from_bytes(&bytes).unwrap();

    let VideoInputDefinition::Digital(input) = edid.base.video_input_definition().unwrap() else {
        panic!("expected a digital input");
    };
    assert_eq!(input.bit_depth, Some(DigitalBitDepth::Eight));
    assert_eq!(input.interface, Some(DigitalInterface::DisplayPort));
    assert!(!input.dfp_1x_compatible);
    assert_eq!(input.raw, 0xA5);

    let features = edid.base.feature_support().unwrap();
    assert_eq!(
        features.color_support,
        FeatureColorSupport::YCbCrFormats {
            ycbcr_444: false,
            ycbcr_422: false,
        }
    );
    assert!(features.preferred_timing);
    assert!(features.continuous_frequency);
    assert_eq!(features.raw, 0x03);
}

#[test]
fn vsp_vesa_dmt_bitmap_is_typed_and_aggregated() {
    let bytes = load("linuxhw-vsp0ace-bbd85289d441.bin");
    let edid = Edid::from_bytes(&bytes).unwrap();
    let bitmaps: Vec<_> = edid
        .extensions
        .iter()
        .flat_map(|extension| {
            display_id_views(extension, DisplayIdDataBlockKind::VesaDmtTimings).unwrap_or_default()
        })
        .filter_map(|view| match view {
            DisplayIdDataBlockView::VesaDmtTimings { timings } => Some(timings),
            _ => None,
        })
        .collect();
    assert_eq!(bitmaps.len(), 1);
    assert_eq!(bitmaps[0].ids(), vec![0x1C, 0x23, 0x33, 0x3A, 0x45]);
    assert!(bitmaps[0].supports(0x1C));
    assert!(!bitmaps[0].supports(0x1D));

    let dmt_codes: Vec<u16> = edid
        .display_capabilities()
        .timings
        .iter()
        .filter_map(|timing| match &timing.timing {
            DisplayTiming::Enumerated(enumerated) if enumerated.code_type == 0 => {
                Some(enumerated.code)
            }
            _ => None,
        })
        .collect();
    assert_eq!(dmt_codes, vec![0x1C, 0x23, 0x33, 0x3A, 0x45]);
}

#[test]
fn philips_video_format_preference_is_typed() {
    let edid = Edid::from_bytes(&load("linuxhw-philips-phl0000-2e1586318014.bin")).unwrap();
    let cta = &edid.extensions[0];
    let preferences: Vec<_> = cta_views(cta, CtaDataBlockKind::VideoFormatPreference)
        .unwrap()
        .into_iter()
        .filter_map(|view| match view {
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VideoFormatPreference(pref)) => {
                Some(pref)
            }
            _ => None,
        })
        .collect();
    assert_eq!(preferences.len(), 1);
    assert_eq!(preferences[0].svrs, vec![0x61, 0x5D, 0x5F, 0x10]);
    assert_eq!(
        preferences[0].references(),
        vec![
            CtaVideoFormatPreferenceReference::Vic(97),
            CtaVideoFormatPreferenceReference::Vic(93),
            CtaVideoFormatPreferenceReference::Vic(95),
            CtaVideoFormatPreferenceReference::Vic(16),
        ]
    );
    let block = cta
        .cta_data_blocks()
        .unwrap()
        .into_iter()
        .find(|block| block.payload.first().copied() == Some(0x0D))
        .unwrap();
    assert_eq!(block.view().unwrap().to_data_block().unwrap(), block);
}

#[test]
fn tcl_hdmi_audio_is_typed() {
    let edid = Edid::from_bytes(&load("linuxhw-tcl-tcl5655-1723ff2dc6d1.bin")).unwrap();
    let cta = &edid.extensions[0];
    let audio_blocks: Vec<_> = cta_views(cta, CtaDataBlockKind::HdmiAudio)
        .unwrap()
        .into_iter()
        .filter_map(|view| match view {
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(audio)) => Some(audio),
            _ => None,
        })
        .collect();
    assert_eq!(audio_blocks.len(), 1);
    let audio = &audio_blocks[0];
    assert_eq!(audio.max_streams, 1);
    assert!(audio.ms_non_mixed);
    assert_eq!(
        audio.descriptors_3d,
        vec![
            CtaAudioDescriptor {
                format: 1,
                channels: 12,
                sample_rates: 0x03,
                format_specific: 0x01,
            },
            CtaAudioDescriptor {
                format: 1,
                channels: 12,
                sample_rates: 0x03,
                format_specific: 0x01,
            },
        ]
    );
    assert_eq!(
        audio.speaker_allocation_3d,
        Some(CtaHdmiAudio3dSpeakerAllocation {
            speakers: CtaSpeakerAllocation {
                raw_mask: [0x0F, 0x00, 0x00]
            },
            layout: CtaHdmiAudio3dLayout::Layout10_2,
        })
    );
    let block = cta
        .cta_data_blocks()
        .unwrap()
        .into_iter()
        .find(|block| block.payload.first().copied() == Some(0x12))
        .unwrap();
    assert_eq!(block.view().unwrap().to_data_block().unwrap(), block);
}

#[test]
fn apple_display_parameters_1x_is_typed() {
    let edid = Edid::from_bytes(&load("linuxhw-apple-appae3a-13c3057226b7.bin")).unwrap();
    let display_id = edid
        .extensions
        .iter()
        .find(|extension| extension.raw[0] == 0x70)
        .unwrap();
    let block = display_id
        .display_id_data_blocks()
        .unwrap()
        .into_iter()
        .find(|block| block.tag == 0x01)
        .unwrap();
    let view = block.view().unwrap();
    let DisplayIdDataBlockView::DisplayParameters1x { parameters } = &view else {
        panic!("expected DisplayParameters1x view");
    };
    assert_eq!(parameters.horizontal_image_size_tenth_mm, 0x1740);
    assert_eq!(parameters.vertical_image_size_tenth_mm, 0x0D14);
    assert_eq!(parameters.horizontal_pixel_count, 5120);
    assert_eq!(parameters.vertical_pixel_count, 2880);
    assert_eq!(parameters.features, 0x10);
    assert_eq!(parameters.gamma, 0x78);
    assert_eq!(parameters.aspect_ratio, 0x4E);
    assert_eq!(parameters.dynamic_bpc, 0xBB);
    assert_eq!(view.to_data_block().unwrap(), block);
}

#[test]
fn apple_vendor_blocks_preserve_oui_payload_and_revision() {
    let edid = Edid::from_bytes(&load("linuxhw-apple-appae3a-13c3057226b7.bin")).unwrap();
    let vendors: Vec<_> = edid
        .extensions
        .iter()
        .flat_map(|extension| {
            display_id_views(extension, DisplayIdDataBlockKind::VendorSpecific).unwrap_or_default()
        })
        .filter_map(|view| match view {
            DisplayIdDataBlockView::VendorSpecific { vendor } => Some(vendor),
            _ => None,
        })
        .collect();

    assert_eq!(vendors.len(), 3);
    assert_eq!(vendors[0].revision, 0x81);
    assert_eq!(vendors[0].oui, [0x00, 0x10, 0xFA]);
    assert_eq!(vendors[0].payload, [0x04, 0x01, 0x00, 0x00]);
    assert_eq!(vendors[1].revision, 0);
    assert_eq!(vendors[1].oui, [0x3A, 0x02, 0x92]);
    assert_eq!(vendors[1].payload, [0x81, 0x00]);
    assert_eq!(vendors[2].revision, 0);
    assert_eq!(vendors[2].oui, [0x00, 0x10, 0xFA]);
    assert_eq!(
        vendors[2].payload,
        [
            0x05, 0x01, 0x01, 0x00, 0x60, 0xC0, 0xD2, 0xFF, 0x55, 0x00, 0x10, 0x00, 0x10
        ]
    );

    // Typed re-encoding preserves the original tag, revision, OUI, and payload.
    let display_id = edid
        .extensions
        .iter()
        .find(|extension| extension.raw[0] == 0x70)
        .unwrap();
    let mut originals = 0;
    for block in display_id.display_id_data_blocks().unwrap() {
        if !matches!(block.tag, 0x7E | 0x7F) {
            continue;
        }
        originals += 1;
        let encoded = block
            .view()
            .unwrap()
            .to_data_block_with_tag(block.tag)
            .unwrap();
        assert_eq!(encoded, block);
    }
    assert_eq!(originals, 3);
}

#[test]
fn asus_display_interface_is_typed_and_not_features() {
    let edid = Edid::from_bytes(&load("linuxhw-asus-aus25b5-1d0b109a50e2.bin")).unwrap();
    let interfaces: Vec<_> = edid
        .extensions
        .iter()
        .flat_map(|extension| {
            display_id_views(extension, DisplayIdDataBlockKind::DisplayInterface)
                .unwrap_or_default()
        })
        .filter_map(|view| match view {
            DisplayIdDataBlockView::DisplayInterface { interface } => Some(interface),
            _ => None,
        })
        .collect();
    assert_eq!(interfaces.len(), 1);
    let interface = &interfaces[0];
    assert_eq!(
        interface.interface_type,
        DisplayIdInterfaceType::DisplayPort
    );
    assert_eq!(interface.link_count, 4);
    assert_eq!(
        (
            interface.standard_version_major,
            interface.standard_version_minor
        ),
        (1, 4)
    );
    assert!(interface.supports_rgb_bpc(8));
    assert!(interface.supports_rgb_bpc(10));
    assert!(interface.supports_rgb_bpc(12));
    assert!(!interface.supports_rgb_bpc(6));
    assert!(!interface.supports_rgb_bpc(14));
    assert!(interface.supports_ycbcr444_bpc(12));
    assert!(interface.supports_ycbcr422_bpc(12));
    assert_eq!(
        interface.content_protection,
        DisplayIdContentProtection::Hdcp
    );
    assert_eq!(interface.content_protection_version_major, 2);
    assert_eq!(interface.content_protection_version_minor, 0);
    assert_eq!(interface.spread_spectrum, DisplayIdSpreadSpectrum::Down);
    assert_eq!(interface.spread_spectrum_tenths_percent, 5);

    let features: Vec<_> = edid
        .extensions
        .iter()
        .flat_map(|extension| {
            display_id_views(extension, DisplayIdDataBlockKind::InterfaceFeatures)
                .unwrap_or_default()
        })
        .filter_map(|view| match view {
            DisplayIdDataBlockView::InterfaceFeatures { features } => Some(features),
            _ => None,
        })
        .collect();
    assert!(features.is_empty(), "0x0F must not decode as 0x26");
}

#[test]
fn asus_color_characteristics_is_typed() {
    let edid = Edid::from_bytes(&load("linuxhw-asus-aus25b5-1d0b109a50e2.bin")).unwrap();
    let characteristics: Vec<_> = edid
        .extensions
        .iter()
        .flat_map(|extension| {
            display_id_views(extension, DisplayIdDataBlockKind::ColorCharacteristics)
                .unwrap_or_default()
        })
        .filter_map(|view| match view {
            DisplayIdDataBlockView::ColorCharacteristics { characteristics } => {
                Some(characteristics)
            }
            _ => None,
        })
        .collect();
    assert_eq!(characteristics.len(), 1);
    let color = &characteristics[0];
    assert!(!color.cie_1976);
    assert_eq!(color.transfer_characteristics_id, 0);
    assert!(!color.temporal_color);
    let DisplayIdColorPrimaries::Coordinates(primaries) = &color.primaries else {
        panic!("expected explicit primaries");
    };
    assert_eq!(
        primaries,
        &vec![
            DisplayIdColorPoint {
                x: 0x0A55,
                y: 0x0583,
            },
            DisplayIdColorPoint {
                x: 0x04F0,
                y: 0x0A3E,
            },
            DisplayIdColorPoint {
                x: 0x0260,
                y: 0x00C8,
            },
        ]
    );
    assert_eq!(
        color.white_points,
        vec![DisplayIdColorPoint {
            x: 0x0501,
            y: 0x0544,
        }]
    );

    let display_id = edid
        .extensions
        .iter()
        .find(|extension| extension.display_id_data_blocks().is_ok())
        .unwrap();
    let block = display_id
        .display_id_data_blocks()
        .unwrap()
        .into_iter()
        .find(|block| block.tag == 0x02)
        .unwrap();
    assert_eq!(block.view().unwrap().to_data_block().unwrap(), block);
}

#[test]
fn sdc4206_brightness_luminance_range_is_typed() {
    let edid = Edid::from_bytes(&load("linuxhw-sdc4206-d31d4b48498f.bin")).unwrap();
    let ranges: Vec<_> = edid
        .extensions
        .iter()
        .flat_map(|extension| {
            display_id_views(extension, DisplayIdDataBlockKind::BrightnessLuminanceRange)
                .unwrap_or_default()
        })
        .filter_map(|view| match view {
            DisplayIdDataBlockView::BrightnessLuminanceRange { range } => Some(range),
            _ => None,
        })
        .collect();
    assert_eq!(ranges.len(), 1);
    let range = &ranges[0];
    assert_eq!(range.minimum_sdr_luminance, 0x1018);
    assert_eq!(range.maximum_suggested_sdr_luminance, 0x5FD0);
    assert_eq!(range.maximum_boost_sdr_luminance, 0x644C);
    let min = range.minimum_sdr_luminance_nits().unwrap();
    assert!((min - 0.000_499_725_34).abs() < 1e-9, "min = {min}");
    assert_eq!(range.maximum_suggested_sdr_luminance_nits(), Some(500.0));
    assert_eq!(range.maximum_boost_sdr_luminance_nits(), Some(1100.0));

    let display_id = edid
        .extensions
        .iter()
        .find(|extension| extension.display_id_data_blocks().is_ok())
        .unwrap();
    let block = display_id
        .display_id_data_blocks()
        .unwrap()
        .into_iter()
        .find(|block| block.tag == 0x2E)
        .unwrap();
    assert_eq!(block.view().unwrap().to_data_block().unwrap(), block);
}

#[test]
fn real_hardware_corpus_derivatives_fail_deterministically() {
    for case in CORPUS {
        let bytes = load(case.file);

        let truncated = &bytes[..bytes.len() - 128];
        assert!(
            matches!(
                Edid::from_bytes(truncated),
                Err(EdidError::ExtensionCountMismatch { .. })
            ),
            "{}: truncated sequence must report a count mismatch",
            case.file
        );

        let mut corrupt = bytes.clone();
        let last = corrupt.len() - 1;
        corrupt[last] ^= 0xFF;
        assert!(
            matches!(
                Edid::from_bytes(&corrupt),
                Err(EdidError::InvalidChecksum { .. })
            ),
            "{}: corrupt checksum must be reported",
            case.file
        );
    }
}

#[test]
fn same035_type_x_timings_expand_through_cvt_rb() {
    let edid = Edid::from_bytes(&load("linuxhw-same035-ba65699a0a35.bin")).unwrap();
    let mut found = false;
    for extension in &edid.extensions {
        let Ok(blocks) = extension.display_id_data_blocks() else {
            continue;
        };
        for block in blocks {
            let DisplayIdDataBlockView::TypeXTiming { timings } = block.view().unwrap() else {
                continue;
            };
            found = true;
            assert_eq!(timings.len(), 3);
            assert!(
                timings
                    .iter()
                    .all(|timing| timing.formula == 1 && timing.v_refresh_hz == 240)
            );
            let clocks: Vec<u32> = timings
                .iter()
                .map(|timing| timing.to_detailed_timing().unwrap().pixel_clock_khz)
                .collect();
            assert_eq!(clocks, [2_331_750, 1_056_750, 606_500]);
        }
    }
    assert!(found, "fixture has no Type X timing block");

    let type_x = edid
        .display_capabilities()
        .timings
        .into_iter()
        .filter(|timing| matches!(timing.timing, DisplayTiming::TypeX(_)))
        .count();
    assert_eq!(type_x, 3);
}

#[test]
fn mi_cta_vtdbs_are_typed() {
    let edid = Edid::from_bytes(&load("linuxhw-mi-xmi27b4-47e309ecf78b.bin")).unwrap();
    let mut type7 = 0;
    let mut type_x = Vec::new();
    for extension in &edid.extensions {
        type7 += cta_views(extension, CtaDataBlockKind::VtdbType7)
            .unwrap()
            .len();
        for view in cta_views(extension, CtaDataBlockKind::VtdbTypeX).unwrap() {
            if let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbTypeX { timings }) =
                view
            {
                type_x.extend(timings);
            }
        }
    }
    assert_eq!(type7, 1);
    assert_eq!(type_x.len(), 5);
    assert_eq!(
        type_x
            .iter()
            .map(|timing| (timing.h_active, timing.v_active, timing.v_refresh_hz))
            .collect::<Vec<_>>(),
        [
            (3840, 2160, 144),
            (2560, 1440, 160),
            (2560, 1440, 144),
            (1920, 1080, 160),
            (1920, 1080, 144),
        ]
    );
}

#[test]
fn eeodb_fixture_serializes_through_both_pipelines() {
    let bytes = load("linuxhw-mi-xmi27b4-47e309ecf78b.bin");

    let strict = serialize_resolutions_checked(Some(&bytes), &[])
        .expect("EEODB EDID must pass strict serialization");
    let reparsed = Edid::from_bytes(&strict.bytes).expect("strict output must reparse");
    assert_eq!(reparsed.extensions.len(), 2);
    assert_eq!(
        reparsed.extensions[0].cta_hdmi_forum_extension_count(),
        Some(2)
    );
    let blocks = reparsed.extensions[0].cta_data_blocks().unwrap();
    let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumEeodb(eeodb)) =
        blocks[0].view().unwrap()
    else {
        panic!("expected typed EEODB view");
    };
    assert_eq!(eeodb.extension_count, 2);
    assert_eq!(eeodb.raw, vec![0x78, 0x02]);
    assert_eq!(
        blocks[0].view().unwrap().to_data_block().unwrap(),
        blocks[0]
    );

    let compatible = serialize_resolutions(Some(&bytes), &[]);
    let reparsed = Edid::from_bytes(&compatible.bytes).expect("compatibility output must reparse");
    assert_eq!(reparsed.extensions.len(), 2);
    assert_eq!(
        reparsed.extensions[0].cta_hdmi_forum_extension_count(),
        Some(2)
    );
}

#[test]
fn denon_vsadb_fixture_is_typed() {
    let edid = Edid::from_bytes(&load("linuxhw-denon-don0046-3d23e2577321.bin")).unwrap();
    let vendors: Vec<_> = cta_views(&edid.extensions[0], CtaDataBlockKind::VendorSpecificAudio)
        .unwrap()
        .into_iter()
        .filter_map(|view| match view {
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificAudio(vendor)) => {
                Some(vendor)
            }
            _ => None,
        })
        .collect();
    assert_eq!(vendors.len(), 1);
    let CtaVendorSpecificAudioBlock::Dolby(audio) = &vendors[0] else {
        panic!("expected Dolby Audio VSADB");
    };
    assert_eq!(audio.version, 1);
    assert!(audio.headphone_playback_only);
    assert!(audio.height_speaker_zone_present);
    assert!(audio.surround_speaker_zone_present);
    assert!(audio.center_speaker_zone_present);
    assert!(audio.mat_pcm_48khz_only);
    assert_eq!(audio.raw, vec![0x11, 0x46, 0xD0, 0x00, 0xF0, 0x01]);

    let block = edid.extensions[0]
        .cta_data_blocks()
        .unwrap()
        .into_iter()
        .find(|block| block.tag == 7 && block.payload.first() == Some(&0x11))
        .unwrap();
    assert_eq!(block.view().unwrap().to_data_block().unwrap(), block);
}

#[test]
fn hitachi_info_frame_data_block_is_typed() {
    let edid = Edid::from_bytes(&load("linuxhw-hitachi-hec0000-1d0eb12f2abc.bin")).unwrap();
    let block = edid.extensions[0]
        .cta_data_blocks()
        .unwrap()
        .into_iter()
        .find(|block| block.tag == 7 && block.payload.first() == Some(&0x20))
        .unwrap();
    let CtaDataBlockView::Extended(CtaExtendedDataBlockView::InfoFrameDataBlock(info)) =
        block.view().unwrap()
    else {
        panic!("expected typed InfoFrameDataBlock view");
    };
    assert_eq!(info.header_length(), 0);
    assert!(info.header.is_empty());
    assert_eq!(info.vsif_count, 0);
    assert_eq!(info.entries.len(), 1);
    assert_eq!(info.entries[0].info_frame_type, 3);
    assert_eq!(info.entries[0].oui, None);
    assert_eq!(info.entries[0].raw, vec![0x03]);
    assert_eq!(block.view().unwrap().to_data_block().unwrap(), block);
}

#[test]
fn vizio_sink_capability_is_typed() {
    let edid = Edid::from_bytes(&load("linuxhw-vizio-viz1044-04b1736297f0.bin")).unwrap();
    let block = edid.extensions[0]
        .cta_data_blocks()
        .unwrap()
        .into_iter()
        .find(|block| block.tag == 7 && block.payload.first() == Some(&0x79))
        .unwrap();
    let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSinkCapability(scdb)) =
        block.view().unwrap()
    else {
        panic!("expected typed HdmiForumSinkCapability view");
    };
    assert_eq!(scdb.version, 1);
    assert_eq!(scdb.max_tmds_character_rate_mhz, Some(600));
    assert_eq!(scdb.scdc_flags, 0x80);
    assert_eq!(scdb.max_frl_rate, Some(0));
    assert_eq!(scdb.deep_color_420_flags, 0);
    assert_eq!(scdb.vrr_flags, Some(0x02));
    assert_eq!(scdb.vrr_min_hz, Some(40));
    assert_eq!(scdb.vrr_max_hz, Some(60));
    assert_eq!(scdb.dsc_flags, None);
    assert_eq!(block.view().unwrap().to_data_block().unwrap(), block);
}

#[test]
fn cta_vendor_specific_video_blocks_are_typed() {
    let chroma = |x, y| CtaDolbyVisionChromaticity { x, y };

    // Dolby Vision version 0 (Vizio VIZ1018).
    let edid = Edid::from_bytes(&load("linuxhw-vizio-viz1018-b975628ca28e.bin")).unwrap();
    let vendors: Vec<_> = cta_views(&edid.extensions[0], CtaDataBlockKind::VendorSpecificVideo)
        .unwrap()
        .into_iter()
        .filter_map(|view| match view {
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(vendor)) => {
                Some(vendor)
            }
            _ => None,
        })
        .collect();
    assert_eq!(vendors.len(), 1);
    let CtaVendorSpecificVideoBlock::DolbyVision(CtaDolbyVisionVsvdb::V0(v0)) = &vendors[0] else {
        panic!("expected Dolby Vision version 0");
    };
    assert!(!v0.supports_yuv422_12bit);
    assert!(!v0.supports_2160p60);
    assert!(!v0.supports_global_dimming);
    assert_eq!(v0.red, chroma(2725, 1276));
    assert_eq!(v0.green, chroma(1093, 2605));
    assert_eq!(v0.blue, chroma(620, 209));
    assert_eq!(v0.white, chroma(1281, 1348));
    assert_eq!(v0.target_min_pq, 150);
    assert_eq!(v0.target_max_pq, 2980);
    assert_eq!((v0.dm_version_major, v0.dm_version_minor), (2, 8));

    // Dolby Vision version 1 packed unique primaries (Goldstar GSM0001).
    let edid = Edid::from_bytes(&load("linuxhw-goldstar-gsm0001-549a07eb853a.bin")).unwrap();
    let vendors: Vec<_> = cta_views(&edid.extensions[0], CtaDataBlockKind::VendorSpecificVideo)
        .unwrap()
        .into_iter()
        .filter_map(|view| match view {
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(vendor)) => {
                Some(vendor)
            }
            _ => None,
        })
        .collect();
    assert_eq!(vendors.len(), 1);
    let CtaVendorSpecificVideoBlock::DolbyVision(CtaDolbyVisionVsvdb::V1(v1)) = &vendors[0] else {
        panic!("expected Dolby Vision version 1");
    };
    assert!(v1.supports_2160p60);
    assert!(v1.supports_global_dimming);
    assert_eq!(v1.dm_version, 4);
    assert!(v1.p3d65_colorimetry);
    assert!(v1.supports_low_latency);
    assert_eq!(v1.target_min_luminance_code, 4);
    assert_eq!(v1.target_max_luminance_code, 14);
    assert_eq!(v1.red, chroma(2880, 1216));
    assert_eq!(v1.green, chroma(1104, 2784));
    assert_eq!(v1.blue, chroma(512, 128));

    // Dolby Vision version 2 (Dell DELA246).
    let edid = Edid::from_bytes(&load("linuxhw-dell-dela246-4f303139cf4f.bin")).unwrap();
    let vendors: Vec<_> = cta_views(&edid.extensions[0], CtaDataBlockKind::VendorSpecificVideo)
        .unwrap()
        .into_iter()
        .filter_map(|view| match view {
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(vendor)) => {
                Some(vendor)
            }
            _ => None,
        })
        .collect();
    assert_eq!(vendors.len(), 1);
    let CtaVendorSpecificVideoBlock::DolbyVision(CtaDolbyVisionVsvdb::V2(v2)) = &vendors[0] else {
        panic!("expected Dolby Vision version 2");
    };
    assert!(!v2.supports_yuv422_12bit);
    assert!(!v2.supports_backlight_control);
    assert_eq!(v2.dm_version, 5);
    assert_eq!(v2.backlight_min_luminance_nits, 75);
    assert_eq!(v2.interface, CtaDolbyVisionInterface::LowLatencyHdmi);
    assert_eq!(v2.target_min_pq, 0);
    assert_eq!(v2.target_max_pq, 2770);
    assert_eq!(v2.red, chroma(2816, 1248));
    assert_eq!(v2.green, chroma(976, 2928));
    assert_eq!(v2.blue, chroma(592, 224));

    // HDR10+ VSVDB (Samsung SAME035, byte 0x39).
    let edid = Edid::from_bytes(&load("linuxhw-same035-ba65699a0a35.bin")).unwrap();
    let mut hdr = Vec::new();
    for extension in &edid.extensions {
        hdr.extend(
            cta_views(extension, CtaDataBlockKind::VendorSpecificVideo)
                .unwrap_or_default()
                .into_iter()
                .filter_map(|view| match view {
                    CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
                        vendor,
                    )) => Some(vendor),
                    _ => None,
                }),
        );
    }
    assert_eq!(hdr.len(), 1);
    let CtaVendorSpecificVideoBlock::Hdr10Plus(hdr10) = &hdr[0] else {
        panic!("expected HDR10+ VSVDB");
    };
    assert_eq!(hdr10.application_version, 1);
    assert_eq!(hdr10.full_frame_peak_luminance_index, 2);
    assert_eq!(hdr10.peak_luminance_index, 3);

    // Every VSVDB in these fixtures re-encodes byte-for-byte from its typed view.
    for file in [
        "linuxhw-vizio-viz1018-b975628ca28e.bin",
        "linuxhw-goldstar-gsm0001-549a07eb853a.bin",
        "linuxhw-dell-dela246-4f303139cf4f.bin",
        "linuxhw-same035-ba65699a0a35.bin",
    ] {
        let edid = Edid::from_bytes(&load(file)).unwrap();
        for extension in &edid.extensions {
            let Ok(blocks) = extension.cta_data_blocks() else {
                continue;
            };
            for block in blocks {
                if block.tag != 7 || block.payload.first().copied() != Some(0x01) {
                    continue;
                }
                let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(_)) =
                    block.view().unwrap()
                else {
                    panic!("{file}: extended tag 0x01 did not decode as VSVDB");
                };
                assert_eq!(
                    block.view().unwrap().to_data_block().unwrap(),
                    block,
                    "{file}: VSVDB re-encode changed bytes"
                );
            }
        }
    }
}
