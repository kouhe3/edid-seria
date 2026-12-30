//! Per-kind DisplayID data-block codec table.
//!
//! Every [`DisplayIdDataBlockKind`] owns one [`DisplayIdCodec`] entry that
//! gathers its raw tag set, canonical tag rule, decoder, and encoder. Public
//! `view` / `to_data_block` methods are thin adapters over this table.

use super::{
    DisplayIdDataBlock, DisplayIdDataBlockKind, DisplayIdDataBlockView, DisplayIdStringBlock,
    ExtensionError, ExtensionWriteError, MAX_DISPLAY_ID_PAYLOAD, check_display_id_payload_length,
    decode_adaptive_sync, decode_brightness_luminance_range, decode_color_characteristics,
    decode_container_id, decode_cta_vic_timings, decode_detailed_timings,
    decode_display_device_data, decode_display_interface, decode_display_parameters,
    decode_display_parameters_1x, decode_dynamic_video_timing_range,
    decode_enumerated_timing_codes, decode_formula_timings, decode_interface_features,
    decode_interface_power_sequencing, decode_product_identification, decode_stereo_interface,
    decode_tiled_display_topology, decode_transfer_characteristics, decode_type_x_timings,
    decode_type2_timings, decode_type3_timings, decode_type5_timings, decode_type6_timings,
    decode_vendor_specific, decode_vesa_dmt_timings, decode_video_timing_range_limits,
    encode_adaptive_sync_descriptors, encode_display_id_timing, encode_stereo_interface,
    encode_type2_timing, encode_type3_timing, encode_type5_timing, encode_type6_timing,
    parse_cta_data_blocks, type6_timing_len,
};

pub(super) struct DisplayIdCodec {
    pub(super) kind: DisplayIdDataBlockKind,
    pub(super) tags: &'static [u8],
    matches_view: fn(&DisplayIdDataBlockView) -> bool,
    canonical_tag: fn(&DisplayIdDataBlockView) -> u8,
    decode: fn(&DisplayIdDataBlock) -> Result<DisplayIdDataBlockView, ExtensionError>,
    encode: fn(&DisplayIdDataBlockView, u8) -> Result<DisplayIdDataBlock, ExtensionWriteError>,
}

pub(super) const DISPLAY_ID_CODECS: &[DisplayIdCodec] = &[
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::ProductIdentification,
        tags: &[0x00, 0x20],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::ProductIdentification { .. }),
        canonical_tag: |_view| 0x00,
        decode: |block| {
            Ok(DisplayIdDataBlockView::ProductIdentification {
                product: decode_product_identification(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::ProductIdentification { product } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if !(2000..=2255).contains(&product.year) {
                return Err(ExtensionWriteError::InvalidDisplayIdProductField {
                    field: "year",
                    value: product.year as u32,
                    maximum: 2255,
                });
            }
            if product.product_name.len() > u8::MAX as usize {
                return Err(ExtensionWriteError::InvalidDisplayIdProductField {
                    field: "product_name",
                    value: product.product_name.len() as u32,
                    maximum: u8::MAX as u32,
                });
            }
            let mut payload = Vec::with_capacity(12 + product.product_name.len());
            payload.extend_from_slice(&product.vendor_id);
            payload.extend_from_slice(&product.product_code.to_le_bytes());
            payload.extend_from_slice(&product.serial_number.to_le_bytes());
            payload.push(product.week_of_manufacture);
            payload.push((product.year - 2000) as u8);
            payload.push(product.product_name.len() as u8);
            payload.extend_from_slice(&product.product_name);
            check_display_id_payload_length(payload.len())?;
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::DisplayParameters,
        tags: &[0x21],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::DisplayParameters { .. }),
        canonical_tag: |_view| 0x21,
        decode: |block| {
            Ok(DisplayIdDataBlockView::DisplayParameters {
                parameters: decode_display_parameters(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::DisplayParameters { parameters } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            check_display_id_payload_length(parameters.raw.len())?;
            if parameters.raw.len() < 29 {
                return Err(ExtensionWriteError::DisplayIdPayloadTooShort {
                    tag,
                    length: parameters.raw.len(),
                    minimum: 29,
                });
            }
            let mut payload = parameters.raw.clone();
            payload[0..2].copy_from_slice(&parameters.horizontal_image_size_mm.to_le_bytes());
            payload[2..4].copy_from_slice(&parameters.vertical_image_size_mm.to_le_bytes());
            payload[4..6].copy_from_slice(&parameters.horizontal_pixel_count.to_le_bytes());
            payload[6..8].copy_from_slice(&parameters.vertical_pixel_count.to_le_bytes());
            payload[8] = parameters.features;
            payload[9..12].copy_from_slice(&parameters.primary_color_1);
            payload[12..15].copy_from_slice(&parameters.primary_color_2);
            payload[15..18].copy_from_slice(&parameters.primary_color_3);
            payload[18..21].copy_from_slice(&parameters.white_point);
            payload[21..23].copy_from_slice(&parameters.max_luminance_full.to_le_bytes());
            payload[23..25].copy_from_slice(&parameters.max_luminance_10_percent.to_le_bytes());
            payload[25..27].copy_from_slice(&parameters.min_luminance.to_le_bytes());
            payload[27] = parameters.color_depth_and_technology;
            payload[28] = parameters.gamma_eotf;
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::DisplayParameters1x,
        tags: &[0x01],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::DisplayParameters1x { .. }),
        canonical_tag: |_view| 0x01,
        decode: |block| {
            Ok(DisplayIdDataBlockView::DisplayParameters1x {
                parameters: decode_display_parameters_1x(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::DisplayParameters1x { parameters } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            check_display_id_payload_length(12)?;
            let mut payload = Vec::with_capacity(12);
            payload.extend_from_slice(&parameters.horizontal_image_size_tenth_mm.to_le_bytes());
            payload.extend_from_slice(&parameters.vertical_image_size_tenth_mm.to_le_bytes());
            payload.extend_from_slice(&parameters.horizontal_pixel_count.to_le_bytes());
            payload.extend_from_slice(&parameters.vertical_pixel_count.to_le_bytes());
            payload.push(parameters.features);
            payload.push(parameters.gamma);
            payload.push(parameters.aspect_ratio);
            payload.push(parameters.dynamic_bpc);
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::ColorCharacteristics,
        tags: &[0x02],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::ColorCharacteristics { .. }),
        canonical_tag: |_view| 0x02,
        decode: |block| {
            Ok(DisplayIdDataBlockView::ColorCharacteristics {
                characteristics: decode_color_characteristics(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::ColorCharacteristics { characteristics } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if characteristics.transfer_characteristics_id > 0x0F {
                return Err(
                    ExtensionWriteError::InvalidDisplayIdColorCharacteristicsField {
                        field: "transfer_characteristics_id",
                        value: u32::from(characteristics.transfer_characteristics_id),
                        maximum: 15,
                    },
                );
            }
            if characteristics.white_points.len() > 15 {
                return Err(
                    ExtensionWriteError::InvalidDisplayIdColorCharacteristicsField {
                        field: "white_points",
                        value: characteristics.white_points.len() as u32,
                        maximum: 15,
                    },
                );
            }
            let (primary_count, points, color_space) = match &characteristics.primaries {
                super::DisplayIdColorPrimaries::ColorSpace(space) => {
                    (0usize, &[][..], Some(space.to_byte()))
                }
                super::DisplayIdColorPrimaries::Coordinates(points) => {
                    if points.is_empty() {
                        return Err(
                            ExtensionWriteError::InvalidDisplayIdColorCharacteristicsLayout {
                                reason: "custom primaries require at least one point",
                            },
                        );
                    }
                    if points.len() > 7 {
                        return Err(
                            ExtensionWriteError::InvalidDisplayIdColorCharacteristicsField {
                                field: "primaries",
                                value: points.len() as u32,
                                maximum: 7,
                            },
                        );
                    }
                    (points.len(), points.as_slice(), None)
                }
            };
            for point in points.iter().chain(&characteristics.white_points) {
                for (field, value) in [("color_point.x", point.x), ("color_point.y", point.y)] {
                    if value > 0x0FFF {
                        return Err(
                            ExtensionWriteError::InvalidDisplayIdColorCharacteristicsField {
                                field,
                                value: u32::from(value),
                                maximum: 0x0FFF,
                            },
                        );
                    }
                }
            }
            let mut payload =
                Vec::with_capacity(2 + 3 * (points.len() + characteristics.white_points.len()));
            payload.push(
                (u8::from(characteristics.temporal_color) << 7)
                    | (((primary_count as u8) & 0x07) << 4)
                    | ((characteristics.white_points.len() as u8) & 0x0F),
            );
            if let Some(space) = color_space {
                payload.push(space);
            }
            for point in points.iter().chain(&characteristics.white_points) {
                payload.push((point.x & 0xFF) as u8);
                payload.push((((point.x >> 8) & 0x0F) as u8) | (((point.y & 0x0F) as u8) << 4));
                payload.push((point.y >> 4) as u8);
            }
            if let Some(used) = super::color_characteristics_used_len(&characteristics.raw)
                && used < characteristics.raw.len()
            {
                payload.extend_from_slice(&characteristics.raw[used..]);
            }
            check_display_id_payload_length(payload.len())?;
            Ok(DisplayIdDataBlock {
                tag,
                revision: (u8::from(characteristics.cie_1976) << 7)
                    | (characteristics.transfer_characteristics_id << 3)
                    | 1,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::ProductSerialNumber,
        tags: &[0x0A],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::ProductSerialNumber { .. }),
        canonical_tag: |_view| 0x0A,
        decode: |block| {
            Ok(DisplayIdDataBlockView::ProductSerialNumber {
                serial: DisplayIdStringBlock {
                    bytes: block.payload.clone(),
                },
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::ProductSerialNumber { serial } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            check_display_id_payload_length(serial.bytes.len())?;
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload: serial.bytes.clone(),
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::GeneralPurposeAsciiString,
        tags: &[0x0B],
        matches_view: |view| {
            matches!(
                view,
                DisplayIdDataBlockView::GeneralPurposeAsciiString { .. }
            )
        },
        canonical_tag: |_view| 0x0B,
        decode: |block| {
            Ok(DisplayIdDataBlockView::GeneralPurposeAsciiString {
                text: DisplayIdStringBlock {
                    bytes: block.payload.clone(),
                },
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::GeneralPurposeAsciiString { text } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            check_display_id_payload_length(text.bytes.len())?;
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload: text.bytes.clone(),
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::StereoInterface,
        tags: &[0x10, 0x27],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::StereoInterface { .. }),
        canonical_tag: |_view| 0x27,
        decode: |block| {
            Ok(DisplayIdDataBlockView::StereoInterface {
                interface: decode_stereo_interface(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::StereoInterface { interface } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            encode_stereo_interface(interface, tag)
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::DetailedTiming,
        tags: &[0x03, 0x22],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::DetailedTiming { .. }),
        canonical_tag: |view| {
            let DisplayIdDataBlockView::DetailedTiming { timings } = view else {
                return 0x22;
            };
            if timings.is_empty() {
                0x22
            } else if timings
                .iter()
                .all(|timing| timing.pixel_clock_khz % 10 == 0)
            {
                0x03
            } else {
                0x22
            }
        },
        decode: |block| {
            Ok(DisplayIdDataBlockView::DetailedTiming {
                timings: decode_detailed_timings(block, block.tag == 0x03)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::DetailedTiming { timings } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if timings.is_empty() {
                return Err(ExtensionWriteError::DisplayIdPayloadTooShort {
                    tag,
                    length: 0,
                    minimum: 20,
                });
            }
            let type_one = tag == 0x03;
            let length = timings.len().checked_mul(20).ok_or(
                ExtensionWriteError::DisplayIdPayloadTooLong {
                    length: usize::MAX,
                    maximum: MAX_DISPLAY_ID_PAYLOAD,
                },
            )?;
            check_display_id_payload_length(length)?;
            let block_revision = if timings.iter().any(|t| t.ycbcr420) {
                2
            } else {
                0
            };
            let mut payload = Vec::with_capacity(length);
            for (index, timing) in timings.iter().enumerate() {
                payload.extend_from_slice(&encode_display_id_timing(
                    timing,
                    index,
                    type_one,
                    tag,
                    block_revision,
                )?);
            }
            Ok(DisplayIdDataBlock {
                tag,
                revision: block_revision,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::InterfaceFeatures,
        tags: &[0x26],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::InterfaceFeatures { .. }),
        canonical_tag: |_view| 0x26,
        decode: |block| {
            Ok(DisplayIdDataBlockView::InterfaceFeatures {
                features: decode_interface_features(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::InterfaceFeatures { features } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if features.additional_colorspace_count > 7 {
                return Err(ExtensionWriteError::InvalidDisplayIdFeatureField {
                    field: "additional_colorspace_count",
                    value: features.additional_colorspace_count,
                    maximum: 7,
                });
            }
            let mut payload = if features.raw.len() >= 9 {
                features.raw.clone()
            } else {
                vec![0u8; 9]
            };
            check_display_id_payload_length(payload.len())?;
            payload[0] = features.color_depth_rgb;
            payload[1] = features.color_depth_ycbcr444;
            payload[2] = features.color_depth_ycbcr422;
            payload[3] = features.color_depth_ycbcr420;
            payload[4] = features.min_ycbcr420_pixel_rate;
            payload[5] = features.audio_flags;
            payload[6] = features.colorspace_eotf_1;
            payload[7] = features.colorspace_eotf_2;
            payload[8] = features.additional_colorspace_count;
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::DynamicVideoTimingRange,
        tags: &[0x25],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::DynamicVideoTimingRange { .. }),
        canonical_tag: |_view| 0x25,
        decode: |block| {
            Ok(DisplayIdDataBlockView::DynamicVideoTimingRange {
                range: decode_dynamic_video_timing_range(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::DynamicVideoTimingRange { range } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            const MAX_PIXEL_KHZ: u32 = 0x0100_0000;
            if !(1..=MAX_PIXEL_KHZ).contains(&range.min_pixel_clock_khz)
                || !(1..=MAX_PIXEL_KHZ).contains(&range.max_pixel_clock_khz)
                || range.min_pixel_clock_khz > range.max_pixel_clock_khz
            {
                return Err(ExtensionWriteError::InvalidDisplayIdDynamicRange {
                    tag,
                    reason: "pixel clock out of range or min exceeds max",
                });
            }
            if range.min_vfreq_hz == 0
                || range.max_vfreq_hz == 0
                || range.max_vfreq_hz > 1023
                || u16::from(range.min_vfreq_hz) > range.max_vfreq_hz
            {
                return Err(ExtensionWriteError::InvalidDisplayIdDynamicRange {
                    tag,
                    reason: "refresh rate out of range or min exceeds max",
                });
            }
            let mut payload = if range.raw.len() >= 9 {
                range.raw.clone()
            } else {
                vec![0u8; 9]
            };
            check_display_id_payload_length(payload.len())?;
            let min_clock = (range.min_pixel_clock_khz - 1).to_le_bytes();
            payload[0..3].copy_from_slice(&min_clock[..3]);
            let max_clock = (range.max_pixel_clock_khz - 1).to_le_bytes();
            payload[3..6].copy_from_slice(&max_clock[..3]);
            payload[6] = range.min_vfreq_hz;
            payload[7] = (range.max_vfreq_hz & 0xFF) as u8;
            let flags_base = payload[8] & 0x7C;
            let seamless_bit = u8::from(range.seamless_dynamic_video_timing) << 7;
            let upper_vfreq = ((range.max_vfreq_hz >> 8) & 0x03) as u8;
            payload[8] = flags_base | seamless_bit | upper_vfreq;
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::VideoTimingRange1x,
        tags: &[0x09],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::VideoTimingRange1x { .. }),
        canonical_tag: |_view| 0x09,
        decode: |block| {
            Ok(DisplayIdDataBlockView::VideoTimingRange1x {
                range: decode_video_timing_range_limits(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::VideoTimingRange1x { range } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            const MAX_PIXEL_KHZ: u32 = 0x0100_0000;
            if !(1..=MAX_PIXEL_KHZ).contains(&range.min_pixel_clock_khz)
                || !(1..=MAX_PIXEL_KHZ).contains(&range.max_pixel_clock_khz)
                || range.min_pixel_clock_khz > range.max_pixel_clock_khz
            {
                return Err(ExtensionWriteError::InvalidDisplayIdDynamicRange {
                    tag,
                    reason: "pixel clock out of range or min exceeds max",
                });
            }
            if !range.min_pixel_clock_khz.is_multiple_of(10)
                || !range.max_pixel_clock_khz.is_multiple_of(10)
            {
                return Err(ExtensionWriteError::InvalidDisplayIdDynamicRange {
                    tag,
                    reason: "1.x pixel clock must be a multiple of 10 kHz",
                });
            }
            if range.min_hfreq_khz > range.max_hfreq_khz {
                return Err(ExtensionWriteError::InvalidDisplayIdDynamicRange {
                    tag,
                    reason: "horizontal frequency min exceeds max",
                });
            }
            if range.min_vfreq_hz == 0
                || range.max_vfreq_hz == 0
                || range.min_vfreq_hz > range.max_vfreq_hz
            {
                return Err(ExtensionWriteError::InvalidDisplayIdDynamicRange {
                    tag,
                    reason: "vertical refresh out of range or min exceeds max",
                });
            }
            let mut payload = if range.raw.len() >= 15 {
                range.raw.clone()
            } else {
                vec![0u8; 15]
            };
            check_display_id_payload_length(payload.len())?;
            let min_clock = ((range.min_pixel_clock_khz / 10) - 1).to_le_bytes();
            payload[0..3].copy_from_slice(&min_clock[..3]);
            let max_clock = ((range.max_pixel_clock_khz / 10) - 1).to_le_bytes();
            payload[3..6].copy_from_slice(&max_clock[..3]);
            payload[6] = range.min_hfreq_khz;
            payload[7] = range.max_hfreq_khz;
            payload[8..10].copy_from_slice(&range.min_h_blanking.to_le_bytes());
            payload[10] = range.min_vfreq_hz;
            payload[11] = range.max_vfreq_hz;
            payload[12..14].copy_from_slice(&range.min_v_blanking.to_le_bytes());
            let mut flags = payload[14] & 0x0F;
            flags |= u8::from(range.supports_interlaced) << 7;
            flags |= u8::from(range.supports_cvt) << 6;
            flags |= u8::from(range.supports_cvt_reduced_blanking) << 5;
            flags |= u8::from(range.discrete_frequency) << 4;
            payload[14] = flags;
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::FormulaTiming,
        tags: &[0x24],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::FormulaTiming { .. }),
        canonical_tag: |_view| 0x24,
        decode: |block| {
            Ok(DisplayIdDataBlockView::FormulaTiming {
                timings: decode_formula_timings(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::FormulaTiming { timings } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if timings.is_empty() {
                return Err(ExtensionWriteError::DisplayIdPayloadTooShort {
                    tag,
                    length: 0,
                    minimum: 6,
                });
            }
            let mut payload = Vec::with_capacity(timings.len() * 6);
            for (index, timing) in timings.iter().enumerate() {
                if timing.h_active == 0
                    || timing.v_active == 0
                    || timing.v_refresh_hz == 0
                    || timing.v_refresh_hz > 256
                {
                    return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
                        tag,
                        index,
                        field: "formula_timing",
                        value: timing.h_active as u32,
                        maximum: 65_536,
                    });
                }
                if timing.stereo_3d > 3 {
                    return Err(ExtensionWriteError::InvalidDisplayIdFeatureField {
                        field: "stereo_3d",
                        value: timing.stereo_3d,
                        maximum: 3,
                    });
                }
                let options = (timing.stereo_3d << 5)
                    | (u8::from(timing.ntsc_refresh) << 4)
                    | (timing.formula & 0x07);
                payload.push(options);
                payload.extend_from_slice(&(timing.h_active - 1).to_le_bytes());
                payload.extend_from_slice(&(timing.v_active - 1).to_le_bytes());
                payload.push((timing.v_refresh_hz - 1) as u8);
            }
            check_display_id_payload_length(payload.len())?;
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::TypeXTiming,
        tags: &[0x2A],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::TypeXTiming { .. }),
        canonical_tag: |_view| 0x2A,
        decode: |block| {
            Ok(DisplayIdDataBlockView::TypeXTiming {
                timings: decode_type_x_timings(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::TypeXTiming { timings } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if timings.is_empty() {
                return Err(ExtensionWriteError::DisplayIdPayloadTooShort {
                    tag,
                    length: 0,
                    minimum: 6,
                });
            }
            let size = if timings.iter().any(|timing| timing.alt_min_v_blank) {
                8
            } else if timings.iter().any(|timing| {
                timing.delta_h_blank != 0
                    || timing.additional_v_blank != 0
                    || timing.v_refresh_hz > 256
            }) {
                7
            } else {
                6
            };
            let mut payload = Vec::with_capacity(timings.len() * size);
            for (index, timing) in timings.iter().enumerate() {
                let encode_field = |field: &'static str, value: u32, maximum: u32| {
                    if !(1..=maximum).contains(&value) {
                        return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
                            tag,
                            index,
                            field,
                            value,
                            maximum,
                        });
                    }
                    Ok(value - 1)
                };
                let h_active = encode_field("h_active", timing.h_active, 65_536)?;
                let v_active = encode_field("v_active", timing.v_active, 65_536)?;
                let refresh = encode_field("v_refresh_hz", u32::from(timing.v_refresh_hz), 1024)?;
                if timing.formula > 7 {
                    return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
                        tag,
                        index,
                        field: "formula",
                        value: u32::from(timing.formula),
                        maximum: 7,
                    });
                }
                if timing.delta_h_blank > 7 {
                    return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
                        tag,
                        index,
                        field: "delta_h_blank",
                        value: u32::from(timing.delta_h_blank),
                        maximum: 7,
                    });
                }
                if timing.additional_v_blank > 7 {
                    return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
                        tag,
                        index,
                        field: "additional_v_blank",
                        value: u32::from(timing.additional_v_blank),
                        maximum: 7,
                    });
                }
                payload.push(
                    (u8::from(timing.ycbcr420) << 7)
                        | (timing.stereo_3d.bits() << 5)
                        | (u8::from(timing.vr_hb) << 4)
                        | (u8::from(timing.early_vsync) << 3)
                        | timing.formula,
                );
                payload.extend_from_slice(&(h_active as u16).to_le_bytes());
                payload.extend_from_slice(&(v_active as u16).to_le_bytes());
                payload.push((refresh & 0xFF) as u8);
                if size >= 7 {
                    payload.push(
                        (((refresh >> 8) & 0x03) as u8)
                            | (timing.delta_h_blank << 2)
                            | (timing.additional_v_blank << 5),
                    );
                }
                if size >= 8 {
                    payload.push(u8::from(timing.alt_min_v_blank));
                }
            }
            check_display_id_payload_length(payload.len())?;
            Ok(DisplayIdDataBlock {
                tag,
                revision: ((size - 6) as u8) << 4,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::AdaptiveSync,
        tags: &[0x2B],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::AdaptiveSync { .. }),
        canonical_tag: |_view| 0x2B,
        decode: |block| {
            Ok(DisplayIdDataBlockView::AdaptiveSync {
                descriptors: decode_adaptive_sync(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::AdaptiveSync { descriptors } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            encode_adaptive_sync_descriptors(descriptors, tag)
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::ContainerId,
        tags: &[0x29],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::ContainerId { .. }),
        canonical_tag: |_view| 0x29,
        decode: |block| {
            Ok(DisplayIdDataBlockView::ContainerId {
                container: decode_container_id(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::ContainerId { container } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload: container.id.to_vec(),
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::Type2Timing,
        tags: &[0x04],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::Type2Timing { .. }),
        canonical_tag: |_view| 0x04,
        decode: |block| {
            Ok(DisplayIdDataBlockView::Type2Timing {
                timings: decode_type2_timings(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::Type2Timing { timings } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if timings.is_empty() {
                return Err(ExtensionWriteError::DisplayIdPayloadTooShort {
                    tag,
                    length: 0,
                    minimum: 11,
                });
            }
            let length = timings.len().checked_mul(11).ok_or(
                ExtensionWriteError::DisplayIdPayloadTooLong {
                    length: usize::MAX,
                    maximum: MAX_DISPLAY_ID_PAYLOAD,
                },
            )?;
            check_display_id_payload_length(length)?;
            let mut payload = Vec::with_capacity(length);
            for (index, timing) in timings.iter().enumerate() {
                payload.extend_from_slice(&encode_type2_timing(timing, index, tag)?);
            }
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::Type3Timing,
        tags: &[0x05],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::Type3Timing { .. }),
        canonical_tag: |_view| 0x05,
        decode: |block| {
            Ok(DisplayIdDataBlockView::Type3Timing {
                timings: decode_type3_timings(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::Type3Timing { timings } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if timings.is_empty() {
                return Err(ExtensionWriteError::DisplayIdPayloadTooShort {
                    tag,
                    length: 0,
                    minimum: 3,
                });
            }
            let length = timings.len().checked_mul(3).ok_or(
                ExtensionWriteError::DisplayIdPayloadTooLong {
                    length: usize::MAX,
                    maximum: MAX_DISPLAY_ID_PAYLOAD,
                },
            )?;
            check_display_id_payload_length(length)?;
            let mut payload = Vec::with_capacity(length);
            for (index, timing) in timings.iter().enumerate() {
                payload.extend_from_slice(&encode_type3_timing(timing, index, tag)?);
            }
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::Type5Timing,
        tags: &[0x11],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::Type5Timing { .. }),
        canonical_tag: |_view| 0x11,
        decode: |block| {
            Ok(DisplayIdDataBlockView::Type5Timing {
                timings: decode_type5_timings(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::Type5Timing { timings } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if timings.is_empty() {
                return Err(ExtensionWriteError::DisplayIdPayloadTooShort {
                    tag,
                    length: 0,
                    minimum: 7,
                });
            }
            let length = timings.len().checked_mul(7).ok_or(
                ExtensionWriteError::DisplayIdPayloadTooLong {
                    length: usize::MAX,
                    maximum: MAX_DISPLAY_ID_PAYLOAD,
                },
            )?;
            check_display_id_payload_length(length)?;
            let mut payload = Vec::with_capacity(length);
            for (index, timing) in timings.iter().enumerate() {
                payload.extend_from_slice(&encode_type5_timing(timing, index, tag)?);
            }
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::Type6Timing,
        tags: &[0x13],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::Type6Timing { .. }),
        canonical_tag: |_view| 0x13,
        decode: |block| {
            Ok(DisplayIdDataBlockView::Type6Timing {
                timings: decode_type6_timings(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::Type6Timing { timings } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if timings.is_empty() {
                return Err(ExtensionWriteError::DisplayIdPayloadTooShort {
                    tag,
                    length: 0,
                    minimum: 14,
                });
            }
            let length = timings.iter().map(type6_timing_len).sum::<usize>();
            check_display_id_payload_length(length)?;
            let mut payload = Vec::with_capacity(length);
            for (index, timing) in timings.iter().enumerate() {
                payload.extend_from_slice(&encode_type6_timing(timing, index, tag)?);
            }
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::VesaDmtTimings,
        tags: &[0x07],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::VesaDmtTimings { .. }),
        canonical_tag: |_view| 0x07,
        decode: |block| {
            Ok(DisplayIdDataBlockView::VesaDmtTimings {
                timings: decode_vesa_dmt_timings(block),
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::VesaDmtTimings { timings } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if timings.bitmap.len() > 10 {
                return Err(ExtensionWriteError::InvalidDisplayIdVesaDmtBitmapLength {
                    length: timings.bitmap.len(),
                    maximum: 10,
                });
            }
            let length = timings
                .bitmap
                .len()
                .checked_add(timings.raw_tail.len())
                .ok_or(ExtensionWriteError::DisplayIdPayloadTooLong {
                    length: usize::MAX,
                    maximum: MAX_DISPLAY_ID_PAYLOAD,
                })?;
            check_display_id_payload_length(length)?;
            let mut payload = Vec::with_capacity(length);
            payload.extend_from_slice(&timings.bitmap);
            payload.extend_from_slice(&timings.raw_tail);
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::CtaVicTimings,
        tags: &[0x08],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::CtaVicTimings { .. }),
        canonical_tag: |_view| 0x08,
        decode: |block| {
            Ok(DisplayIdDataBlockView::CtaVicTimings {
                timings: decode_cta_vic_timings(block),
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::CtaVicTimings { timings } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if timings.bitmap.len() > 8 {
                return Err(ExtensionWriteError::InvalidDisplayIdCtaVicBitmapLength {
                    length: timings.bitmap.len(),
                    maximum: 8,
                });
            }
            let length = timings
                .bitmap
                .len()
                .checked_add(timings.raw_tail.len())
                .ok_or(ExtensionWriteError::DisplayIdPayloadTooLong {
                    length: usize::MAX,
                    maximum: MAX_DISPLAY_ID_PAYLOAD,
                })?;
            check_display_id_payload_length(length)?;
            let mut payload = Vec::with_capacity(length);
            payload.extend_from_slice(&timings.bitmap);
            payload.extend_from_slice(&timings.raw_tail);
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::VendorSpecific,
        tags: &[0x7E, 0x7F],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::VendorSpecific { .. }),
        canonical_tag: |_view| 0x7E,
        decode: |block| {
            Ok(DisplayIdDataBlockView::VendorSpecific {
                vendor: decode_vendor_specific(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::VendorSpecific { vendor } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            let length = 3usize.checked_add(vendor.payload.len()).ok_or(
                ExtensionWriteError::DisplayIdPayloadTooLong {
                    length: usize::MAX,
                    maximum: MAX_DISPLAY_ID_PAYLOAD,
                },
            )?;
            check_display_id_payload_length(length)?;
            let mut payload = Vec::with_capacity(length);
            payload.extend_from_slice(&vendor.oui);
            payload.extend_from_slice(&vendor.payload);
            Ok(DisplayIdDataBlock {
                tag,
                revision: vendor.revision,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::DisplayDeviceData,
        tags: &[0x0C],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::DisplayDeviceData { .. }),
        canonical_tag: |_view| 0x0C,
        decode: |block| {
            Ok(DisplayIdDataBlockView::DisplayDeviceData {
                device: decode_display_device_data(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::DisplayDeviceData { device } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            let native_horizontal = match device.native_horizontal_pixels {
                0 => 0u16,
                value @ 1..=65_536 => (value - 1) as u16,
                value => {
                    return Err(ExtensionWriteError::InvalidDisplayIdDisplayDeviceField {
                        field: "native_horizontal_pixels",
                        value,
                        maximum: 65_536,
                    });
                }
            };
            let native_vertical = match device.native_vertical_pixels {
                0 => 0u16,
                value @ 1..=65_536 => (value - 1) as u16,
                value => {
                    return Err(ExtensionWriteError::InvalidDisplayIdDisplayDeviceField {
                        field: "native_vertical_pixels",
                        value,
                        maximum: 65_536,
                    });
                }
            };
            if !(100..=355).contains(&device.aspect_ratio_x100) {
                return Err(ExtensionWriteError::InvalidDisplayIdDisplayDeviceField {
                    field: "aspect_ratio_x100",
                    value: u32::from(device.aspect_ratio_x100),
                    maximum: 355,
                });
            }
            if device.color_bit_depth > 15 {
                return Err(ExtensionWriteError::InvalidDisplayIdDisplayDeviceField {
                    field: "color_bit_depth",
                    value: u32::from(device.color_bit_depth),
                    maximum: 15,
                });
            }
            if device.response_time_ms > 127 {
                return Err(ExtensionWriteError::InvalidDisplayIdDisplayDeviceField {
                    field: "response_time_ms",
                    value: u32::from(device.response_time_ms),
                    maximum: 127,
                });
            }
            let mode = (device.operating_mode.to_nibble() << 4)
                | (u8::from(device.backlight_switchable) << 3)
                | (u8::from(device.backlight_controllable) << 2);
            let flags = (device.default_orientation.bits() << 6)
                | (device.rotation_capability.bits() << 4)
                | (device.zero_pixel_location.bits() << 2)
                | device.scan_direction.bits();
            let mut payload = Vec::with_capacity(13);
            payload.push(device.technology.to_byte());
            payload.push(mode);
            payload.extend_from_slice(&native_horizontal.to_le_bytes());
            payload.extend_from_slice(&native_vertical.to_le_bytes());
            payload.push((device.aspect_ratio_x100 - 100) as u8);
            payload.push(flags);
            payload.push(device.subpixel_layout.to_byte());
            payload.push(device.horizontal_pitch_hundredths_mm);
            payload.push(device.vertical_pitch_hundredths_mm);
            payload.push(device.color_bit_depth);
            payload.push(
                (u8::from(device.response_time_white_to_black) << 7) | device.response_time_ms,
            );
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::InterfacePowerSequencing,
        tags: &[0x0D],
        matches_view: |view| {
            matches!(
                view,
                DisplayIdDataBlockView::InterfacePowerSequencing { .. }
            )
        },
        canonical_tag: |_view| 0x0D,
        decode: |block| {
            Ok(DisplayIdDataBlockView::InterfacePowerSequencing {
                sequencing: decode_interface_power_sequencing(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::InterfacePowerSequencing { sequencing } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            let check = |field: &'static str, value: u8, maximum: u8| {
                if value > maximum {
                    Err(ExtensionWriteError::InvalidDisplayIdPowerSequencingField {
                        field,
                        value,
                        maximum,
                    })
                } else {
                    Ok(())
                }
            };
            check("t1_min_tenths_ms", sequencing.t1_min_tenths_ms, 15)?;
            check("t1_max_units_2ms", sequencing.t1_max_units_2ms, 15)?;
            check("t2_max_units_2ms", sequencing.t2_max_units_2ms, 63)?;
            check("t3_max_units_2ms", sequencing.t3_max_units_2ms, 63)?;
            check("t4_min_units_10ms", sequencing.t4_min_units_10ms, 127)?;
            check("t5_min_units_10ms", sequencing.t5_min_units_10ms, 63)?;
            check("t6_min_units_10ms", sequencing.t6_min_units_10ms, 63)?;
            let payload = vec![
                (sequencing.t1_min_tenths_ms << 4) | sequencing.t1_max_units_2ms,
                sequencing.t2_max_units_2ms,
                sequencing.t3_max_units_2ms,
                sequencing.t4_min_units_10ms,
                sequencing.t5_min_units_10ms,
                sequencing.t6_min_units_10ms,
            ];
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::TransferCharacteristics,
        tags: &[0x0E],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::TransferCharacteristics { .. }),
        canonical_tag: |_view| 0x0E,
        decode: |block| {
            Ok(DisplayIdDataBlockView::TransferCharacteristics {
                characteristics: decode_transfer_characteristics(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::TransferCharacteristics { characteristics } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if characteristics.identifier > 15 {
                return Err(
                    ExtensionWriteError::InvalidDisplayIdTransferCharacteristicsField {
                        field: "identifier",
                        value: u32::from(characteristics.identifier),
                        maximum: 15,
                    },
                );
            }
            let flags = (u8::from(characteristics.first_curve_is_white) << 7)
                | (u8::from(characteristics.individual_response_curves) << 6)
                | (u8::from(characteristics.four_parameter_curves) << 5);
            let mut payload = Vec::new();
            payload.push(flags);
            for (index, curve) in characteristics.curves.iter().enumerate() {
                match (characteristics.four_parameter_curves, curve) {
                    (
                        true,
                        super::DisplayIdTransferCurve::FourParameter {
                            a0,
                            a1,
                            a2,
                            a3,
                            gamma_x100,
                        },
                    ) => {
                        if !(100..=355).contains(gamma_x100) {
                            return Err(
                                ExtensionWriteError::InvalidDisplayIdTransferCharacteristicsField {
                                    field: "gamma_x100",
                                    value: u32::from(*gamma_x100),
                                    maximum: 355,
                                },
                            );
                        }
                        payload.extend_from_slice(&[
                            5,
                            *a0,
                            *a1,
                            *a2,
                            *a3,
                            (*gamma_x100 - 100) as u8,
                        ]);
                    }
                    (false, super::DisplayIdTransferCurve::Sampled { deltas }) => {
                        if deltas.len() > 254 {
                            return Err(ExtensionWriteError::InvalidDisplayIdTransferCurve {
                                index,
                                reason: "sampled curve has more than 254 deltas",
                            });
                        }
                        payload.push((deltas.len() + 1) as u8);
                        payload.extend_from_slice(deltas);
                    }
                    (true, super::DisplayIdTransferCurve::Sampled { .. }) => {
                        return Err(ExtensionWriteError::InvalidDisplayIdTransferCurve {
                            index,
                            reason: "four-parameter flag requires four-parameter curves",
                        });
                    }
                    (false, super::DisplayIdTransferCurve::FourParameter { .. }) => {
                        return Err(ExtensionWriteError::InvalidDisplayIdTransferCurve {
                            index,
                            reason: "sampled encoding cannot represent four-parameter curves",
                        });
                    }
                }
            }
            check_display_id_payload_length(payload.len())?;
            Ok(DisplayIdDataBlock {
                tag,
                revision: (characteristics.identifier << 4) | 1,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::DisplayInterface,
        tags: &[0x0F],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::DisplayInterface { .. }),
        canonical_tag: |_view| 0x0F,
        decode: |block| {
            Ok(DisplayIdDataBlockView::DisplayInterface {
                interface: decode_display_interface(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::DisplayInterface { interface } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            let check = |field: &'static str, value: u8, maximum: u8| {
                if value > maximum {
                    Err(ExtensionWriteError::InvalidDisplayIdDisplayInterfaceField {
                        field,
                        value: u32::from(value),
                        maximum: u32::from(maximum),
                    })
                } else {
                    Ok(())
                }
            };
            check("link_count", interface.link_count, 15)?;
            check(
                "standard_version_major",
                interface.standard_version_major,
                15,
            )?;
            check(
                "standard_version_minor",
                interface.standard_version_minor,
                15,
            )?;
            check(
                "content_protection_version_major",
                interface.content_protection_version_major,
                15,
            )?;
            check(
                "content_protection_version_minor",
                interface.content_protection_version_minor,
                15,
            )?;
            check(
                "spread_spectrum_tenths_percent",
                interface.spread_spectrum_tenths_percent,
                15,
            )?;
            let mut payload = if interface.raw.len() >= 10 {
                interface.raw.clone()
            } else {
                vec![0u8; 10]
            };
            let low = interface.interface_type.low_nibble(interface.link_count);
            payload[0] = (interface.interface_type.type_code() << 4) | low;
            payload[1] = (interface.standard_version_major << 4) | interface.standard_version_minor;
            payload[2] = interface.rgb_bit_depths;
            payload[3] = interface.ycbcr444_bit_depths;
            payload[4] = interface.ycbcr422_bit_depths;
            payload[5] = (payload[5] & 0xF0) | interface.content_protection.to_nibble();
            payload[6] = (interface.content_protection_version_major << 4)
                | interface.content_protection_version_minor;
            payload[7] = (interface.spread_spectrum.bits() << 6)
                | (payload[7] & 0x30)
                | interface.spread_spectrum_tenths_percent;
            check_display_id_payload_length(payload.len())?;
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::BrightnessLuminanceRange,
        tags: &[0x2E],
        matches_view: |view| {
            matches!(
                view,
                DisplayIdDataBlockView::BrightnessLuminanceRange { .. }
            )
        },
        canonical_tag: |_view| 0x2E,
        decode: |block| {
            Ok(DisplayIdDataBlockView::BrightnessLuminanceRange {
                range: decode_brightness_luminance_range(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::BrightnessLuminanceRange { range } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            let mut payload = Vec::with_capacity(6);
            payload.extend_from_slice(&range.minimum_sdr_luminance.to_le_bytes());
            payload.extend_from_slice(&range.maximum_suggested_sdr_luminance.to_le_bytes());
            payload.extend_from_slice(&range.maximum_boost_sdr_luminance.to_le_bytes());
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::EnumeratedTiming,
        tags: &[0x06, 0x23],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::EnumeratedTiming { .. }),
        canonical_tag: |_view| 0x23,
        decode: |block| {
            Ok(DisplayIdDataBlockView::EnumeratedTiming {
                code_type: (block.revision & 0xC0) >> 6,
                code_size: if block.revision & 0x08 != 0 { 2 } else { 1 },
                codes: decode_enumerated_timing_codes(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::EnumeratedTiming {
                code_type,
                code_size,
                codes,
            } = view
            else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if *code_type > 2 {
                return Err(ExtensionWriteError::InvalidDisplayIdFeatureField {
                    field: "code_type",
                    value: *code_type,
                    maximum: 2,
                });
            }
            if *code_size != 1 && *code_size != 2 {
                return Err(ExtensionWriteError::InvalidDisplayIdFeatureField {
                    field: "code_size",
                    value: *code_size,
                    maximum: 2,
                });
            }
            let mut payload = Vec::with_capacity(codes.len() * (*code_size as usize));
            for &code in codes {
                if code_size == &2 {
                    payload.extend_from_slice(&code.to_le_bytes());
                } else {
                    if code > u8::MAX as u16 {
                        return Err(ExtensionWriteError::InvalidDisplayIdFeatureField {
                            field: "code",
                            value: code as u8,
                            maximum: u8::MAX,
                        });
                    }
                    payload.push(code as u8);
                }
            }
            check_display_id_payload_length(payload.len())?;
            let revision = (*code_type << 6) | if *code_size == 2 { 0x08 } else { 0 };
            Ok(DisplayIdDataBlock {
                tag,
                revision,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::TiledDisplayTopology,
        tags: &[0x12, 0x28],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::TiledDisplayTopology { .. }),
        canonical_tag: |_view| 0x28,
        decode: |block| {
            Ok(DisplayIdDataBlockView::TiledDisplayTopology {
                topology: decode_tiled_display_topology(block)?,
            })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::TiledDisplayTopology { topology } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            if topology.tiles_h == 0
                || topology.tiles_v == 0
                || topology.tile_location_h >= topology.tiles_h
                || topology.tile_location_v >= topology.tiles_v
                || topology.tile_width == 0
                || topology.tile_height == 0
            {
                return Err(ExtensionWriteError::InvalidDisplayIdDynamicRange {
                    tag,
                    reason: "tile count, location, or size is invalid",
                });
            }
            if !topology.has_bevel_info() && topology.pixel_multiplier != 0 {
                return Err(ExtensionWriteError::InvalidDisplayIdDynamicRange {
                    tag,
                    reason: "bevel multiplier set without bevel info",
                });
            }
            if topology.tiles_h > 64
                || topology.tiles_v > 64
                || topology.tile_location_h >= 64
                || topology.tile_location_v >= 64
            {
                return Err(ExtensionWriteError::InvalidDisplayIdDynamicRange {
                    tag,
                    reason: "tile count or location exceeds 6-bit field",
                });
            }
            let mut payload = topology.raw.clone();
            if payload.len() < 22 {
                payload.resize(22, 0);
            }
            check_display_id_payload_length(payload.len())?;
            let num_h_stored = topology.tiles_h - 1;
            let num_v_stored = topology.tiles_v - 1;
            payload[0] = topology.caps;
            payload[1] = ((num_h_stored & 0x0F) << 4) | (num_v_stored & 0x0F);
            payload[2] =
                ((topology.tile_location_h & 0x0F) << 4) | (topology.tile_location_v & 0x0F);
            payload[3] = ((num_h_stored >> 4) & 0x03) << 6
                | ((num_v_stored >> 4) & 0x03) << 4
                | ((topology.tile_location_h >> 4) & 0x03) << 2
                | ((topology.tile_location_v >> 4) & 0x03);
            payload[4..6].copy_from_slice(&(topology.tile_width - 1).to_le_bytes());
            payload[6..8].copy_from_slice(&(topology.tile_height - 1).to_le_bytes());
            payload[8] = topology.pixel_multiplier;
            if topology.has_bevel_info() {
                payload[9] = topology.bevel_top.unwrap_or(0);
                payload[10] = topology.bevel_bottom.unwrap_or(0);
                payload[11] = topology.bevel_right.unwrap_or(0);
                payload[12] = topology.bevel_left.unwrap_or(0);
            }
            payload[13..16].copy_from_slice(&topology.vendor_id);
            payload[16..18].copy_from_slice(&topology.product_code.to_le_bytes());
            payload[18..22].copy_from_slice(&topology.serial_number.to_le_bytes());
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
    DisplayIdCodec {
        kind: DisplayIdDataBlockKind::Cta,
        tags: &[0x81],
        matches_view: |view| matches!(view, DisplayIdDataBlockView::Cta { .. }),
        canonical_tag: |_view| 0x81,
        decode: |block| {
            let raw = block.payload.clone();
            let data_blocks = parse_cta_data_blocks(&block.payload, 0, false)?;
            Ok(DisplayIdDataBlockView::Cta { data_blocks, raw })
        },
        encode: |view, tag| {
            let DisplayIdDataBlockView::Cta { data_blocks, .. } = view else {
                return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
            };
            let mut payload = Vec::new();
            for data_block in data_blocks {
                let typed = data_block.view().map_err(|source| {
                    ExtensionWriteError::InvalidDisplayIdEmbeddedCta { source }
                })?;
                payload.extend_from_slice(&typed.to_data_block()?.encode()?);
            }
            check_display_id_payload_length(payload.len())?;
            Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload,
            })
        },
    },
];

fn codec_for_tag(tag: u8) -> Option<&'static DisplayIdCodec> {
    DISPLAY_ID_CODECS
        .iter()
        .find(|codec| codec.tags.contains(&tag))
}

fn codec_for_view(view: &DisplayIdDataBlockView) -> Option<&'static DisplayIdCodec> {
    DISPLAY_ID_CODECS
        .iter()
        .find(|codec| (codec.matches_view)(view))
}

fn codec_for_kind(kind: DisplayIdDataBlockKind) -> &'static DisplayIdCodec {
    DISPLAY_ID_CODECS
        .iter()
        .find(|codec| codec.kind == kind)
        .expect("DisplayID codec table covers every kind")
}

pub(super) fn kind_tags(kind: DisplayIdDataBlockKind) -> &'static [u8] {
    codec_for_kind(kind).tags
}

pub(super) fn decode(block: &DisplayIdDataBlock) -> Result<DisplayIdDataBlockView, ExtensionError> {
    match codec_for_tag(block.tag) {
        Some(codec) => (codec.decode)(block),
        None => Ok(DisplayIdDataBlockView::Unknown {
            tag: block.tag,
            payload: block.payload.clone(),
        }),
    }
}

pub(super) fn encode_canonical(
    view: &DisplayIdDataBlockView,
) -> Result<DisplayIdDataBlock, ExtensionWriteError> {
    if let Some(codec) = codec_for_view(view) {
        let tag = (codec.canonical_tag)(view);
        return encode_with_tag(view, tag);
    }
    match view {
        DisplayIdDataBlockView::Unknown { tag, .. } => encode_with_tag(view, *tag),
        _ => Err(ExtensionWriteError::InvalidDisplayIdTag { tag: 0 }),
    }
}

pub(super) fn encode_with_tag(
    view: &DisplayIdDataBlockView,
    tag: u8,
) -> Result<DisplayIdDataBlock, ExtensionWriteError> {
    if let Some(codec) = codec_for_view(view) {
        if !codec.tags.contains(&tag) {
            return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
        }
        return (codec.encode)(view, tag);
    }
    if let DisplayIdDataBlockView::Unknown {
        tag: original,
        payload,
    } = view
    {
        if original != &tag {
            return Err(ExtensionWriteError::InvalidDisplayIdTag { tag });
        }
        check_display_id_payload_length(payload.len())?;
        return Ok(DisplayIdDataBlock {
            tag,
            revision: 0,
            payload: payload.clone(),
        });
    }
    Err(ExtensionWriteError::InvalidDisplayIdTag { tag })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeSet, HashSet};

    #[test]
    fn codec_table_covers_every_kind_and_tag_once() {
        assert_eq!(DISPLAY_ID_CODECS.len(), DisplayIdDataBlockKind::ALL.len());
        let mut kinds = HashSet::new();
        let mut tags = BTreeSet::new();
        for (codec, &kind) in DISPLAY_ID_CODECS
            .iter()
            .zip(DisplayIdDataBlockKind::ALL.iter())
        {
            assert_eq!(codec.kind, kind);
            assert!(kinds.insert(kind));
            assert!(!codec.tags.is_empty());
            assert_eq!(kind_tags(kind), codec.tags);
            for &tag in codec.tags {
                assert!(tags.insert(tag), "duplicate DisplayID codec tag {tag:#04X}");
            }
        }
        assert_eq!(kinds.len(), DisplayIdDataBlockKind::ALL.len());
    }
}
