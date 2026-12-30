//! Per-kind CTA-861 data-block codec table.
//!
//! Every [`CtaDataBlockKind`] owns one [`CtaCodec`] entry that gathers its raw
//! tag rule (base tag or extended tag), decoder, and encoder. Public `view` /
//! `to_data_block` methods are thin adapters over this table.

use super::*;
use crate::extensions::{
    DisplayIdDataBlock, DisplayIdDataBlockView, ExtensionError, ExtensionWriteError,
    decode_detailed_timings, decode_type_x_timings, encode_display_id_timing,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CtaTagRule {
    Base(u8),
    Extended(u8),
}

impl CtaTagRule {
    fn matches(self, block: &CtaDataBlock) -> bool {
        match self {
            Self::Base(tag) => block.tag == tag,
            Self::Extended(extended_tag) => {
                block.tag == 7 && block.payload.first() == Some(&extended_tag)
            }
        }
    }
}

pub(super) struct CtaCodec {
    pub(super) kind: CtaDataBlockKind,
    tag: CtaTagRule,
    matches_view: fn(&CtaDataBlockView) -> bool,
    decode: fn(&CtaDataBlock) -> Result<CtaDataBlockView, ExtensionError>,
    encode: fn(&CtaDataBlockView) -> Result<CtaDataBlock, ExtensionWriteError>,
}

pub(super) const CTA_CODECS: &[CtaCodec] = &[
    CtaCodec {
        kind: CtaDataBlockKind::Video,
        tag: CtaTagRule::Base(2),
        matches_view: |view| matches!(view, CtaDataBlockView::Video { .. }),
        decode: |block| {
            if block.payload.is_empty() {
                return Err(ExtensionError::InvalidVideoDataBlockLength { length: 0 });
            }
            let mut modes = Vec::with_capacity(block.payload.len());
            for (index, &code) in block.payload.iter().enumerate() {
                let vic = code & 0x7F;
                if vic == 0 {
                    return Err(ExtensionError::InvalidVideoCode { index });
                }
                modes.push(CtaVideoMode {
                    vic,
                    native: code & 0x80 != 0,
                });
            }
            Ok(CtaDataBlockView::Video { modes })
        },
        encode: |view| {
            let CtaDataBlockView::Video { modes } = view else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 2 });
            };
            if modes.is_empty() {
                return Err(ExtensionWriteError::CtaPayloadTooShort {
                    tag: 2,
                    length: 0,
                    minimum: 1,
                });
            }
            let mut payload = Vec::with_capacity(modes.len());
            for (index, mode) in modes.iter().enumerate() {
                if !(1..=127).contains(&mode.vic) {
                    return Err(ExtensionWriteError::InvalidCtaVideoCode {
                        index,
                        vic: mode.vic,
                    });
                }
                payload.push(mode.vic | u8::from(mode.native) << 7);
            }
            Ok(CtaDataBlock { tag: 2, payload })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::Audio,
        tag: CtaTagRule::Base(1),
        matches_view: |view| matches!(view, CtaDataBlockView::Audio { .. }),
        decode: |block| {
            if block.payload.is_empty() || !block.payload.len().is_multiple_of(3) {
                return Err(ExtensionError::InvalidAudioDataBlockLength {
                    length: block.payload.len(),
                });
            }
            let descriptors = block
                .payload
                .as_chunks::<3>()
                .0
                .iter()
                .map(|bytes| CtaAudioDescriptor {
                    format: bytes[0] >> 3,
                    channels: (bytes[0] & 0x07) + 1,
                    sample_rates: bytes[1],
                    format_specific: bytes[2],
                })
                .collect();
            Ok(CtaDataBlockView::Audio { descriptors })
        },
        encode: |view| {
            let CtaDataBlockView::Audio { descriptors } = view else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 1 });
            };
            if descriptors.is_empty() {
                return Err(ExtensionWriteError::CtaPayloadTooShort {
                    tag: 1,
                    length: 0,
                    minimum: 3,
                });
            }
            let mut payload = Vec::with_capacity(descriptors.len() * 3);
            for (index, descriptor) in descriptors.iter().enumerate() {
                if !(1..=15).contains(&descriptor.format) {
                    return Err(ExtensionWriteError::InvalidCtaAudioFormat {
                        index,
                        format: descriptor.format,
                    });
                }
                if !(1..=8).contains(&descriptor.channels) {
                    return Err(ExtensionWriteError::InvalidCtaAudioChannels {
                        index,
                        channels: descriptor.channels,
                    });
                }
                if descriptor.sample_rates & 0x80 != 0 {
                    return Err(ExtensionWriteError::InvalidCtaAudioSampleRates {
                        index,
                        sample_rates: descriptor.sample_rates,
                    });
                }
                payload.extend_from_slice(&[
                    (descriptor.format << 3) | (descriptor.channels - 1),
                    descriptor.sample_rates,
                    descriptor.format_specific,
                ]);
            }
            Ok(CtaDataBlock { tag: 1, payload })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::SpeakerAllocation,
        tag: CtaTagRule::Base(4),
        matches_view: |view| matches!(view, CtaDataBlockView::SpeakerAllocation(_)),
        decode: |block| {
            if block.payload.is_empty() {
                return Err(ExtensionError::InvalidSpeakerAllocationDataBlockLength { length: 0 });
            }
            let mut raw_mask = [0u8; 3];
            let len = block.payload.len().min(3);
            raw_mask[..len].copy_from_slice(&block.payload[..len]);
            Ok(CtaDataBlockView::SpeakerAllocation(CtaSpeakerAllocation {
                raw_mask,
            }))
        },
        encode: |view| {
            let CtaDataBlockView::SpeakerAllocation(speaker) = view else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 4 });
            };
            Ok(CtaDataBlock {
                tag: 4,
                payload: speaker.raw_mask.to_vec(),
            })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::VendorSpecific,
        tag: CtaTagRule::Base(3),
        matches_view: |view| matches!(view, CtaDataBlockView::VendorSpecific(_)),
        decode: |block| {
            if block.payload.len() < 3 {
                return Err(ExtensionError::TruncatedVendorSpecificDataBlock {
                    length: block.payload.len(),
                });
            }
            let oui = [block.payload[0], block.payload[1], block.payload[2]];
            match oui {
                // HDMI 1.4b OUI: 0x000C03 (Little-Endian: 0x03, 0x0C, 0x00)
                [0x03, 0x0C, 0x00] => {
                    let physical_address = if block.payload.len() >= 5 {
                        [block.payload[3], block.payload[4]]
                    } else {
                        [0, 0]
                    };
                    let deep_color_flags = block.payload.get(5).copied().unwrap_or(0);
                    let max_tmds_clock_mhz = block
                        .payload
                        .get(6)
                        .copied()
                        .filter(|&b| b != 0)
                        .map(|b| b as u16 * 5);
                    let feature_flags = block.payload.get(7).copied().unwrap_or(0);
                    Ok(CtaDataBlockView::VendorSpecific(
                        CtaVendorSpecificBlock::Hdmi14b {
                            physical_address,
                            max_tmds_clock_mhz,
                            deep_color_flags,
                            feature_flags,
                            raw: block.payload.clone(),
                        },
                    ))
                }
                // HDMI Forum OUI: 0xC45DD8 (Little-Endian: 0xD8, 0x5D, 0xC4)
                [0xD8, 0x5D, 0xC4] => {
                    let data = &block.payload[3..];
                    let version = data.first().copied().unwrap_or(1);
                    let max_tmds_character_rate_mhz = data
                        .get(1)
                        .copied()
                        .filter(|&b| b != 0)
                        .map(|b| b as u16 * 5);
                    let scdc_flags = data.get(2).copied().unwrap_or(0);
                    let max_frl_rate = data.get(3).map(|&b| b >> 4);
                    let deep_color_420_flags = data.get(3).map(|&b| b & 0x0F).unwrap_or(0);
                    let vrr_flags = data.get(4).copied();
                    let vrr_min_hz = data.get(5).map(|&b| b & 0x3F).filter(|&b| b != 0);
                    let vrr_max_hz = if data.len() >= 7 {
                        let b5 = data[5];
                        let max = (u16::from(b5 & 0xC0) << 2) | u16::from(data[6]);
                        if max != 0 { Some(max) } else { None }
                    } else {
                        None
                    };
                    let dsc_flags = data.get(7).copied();
                    let dsc_max_slices = data.get(8).copied();
                    let dsc_total_chunk_kbytes = data.get(9).copied();
                    Ok(CtaDataBlockView::VendorSpecific(
                        CtaVendorSpecificBlock::HdmiForum {
                            version,
                            max_tmds_character_rate_mhz,
                            scdc_flags,
                            max_frl_rate,
                            deep_color_420_flags,
                            vrr_flags,
                            vrr_min_hz,
                            vrr_max_hz,
                            dsc_flags,
                            dsc_max_slices,
                            dsc_total_chunk_kbytes,
                            raw: block.payload.clone(),
                        },
                    ))
                }
                // AMD FreeSync OUI: 0x00001A (Little-Endian: 0x1A, 0x00, 0x00)
                [0x1A, 0x00, 0x00] => {
                    let data = &block.payload[3..];
                    let version = data.first().copied().unwrap_or(1);
                    let flags = data.get(1).copied().unwrap_or(0);
                    let min_refresh_hz = data.get(2).copied();
                    let max_refresh_hz = if version > 2 && data.len() > 11 {
                        Some((u16::from(data[11] & 0x03) << 8) | u16::from(data[10]))
                    } else {
                        data.get(3).copied().map(u16::from)
                    };
                    Ok(CtaDataBlockView::VendorSpecific(
                        CtaVendorSpecificBlock::AmdFreeSync {
                            version,
                            min_refresh_hz,
                            max_refresh_hz,
                            flags,
                            raw: block.payload.clone(),
                        },
                    ))
                }
                // Dolby Vision OUI: 0x00D046 (Little-Endian: 0x46, 0xD0, 0x00)
                [0x46, 0xD0, 0x00] => {
                    let version = block.payload.get(3).copied().unwrap_or(0);
                    Ok(CtaDataBlockView::VendorSpecific(
                        CtaVendorSpecificBlock::DolbyVision {
                            version,
                            raw: block.payload.clone(),
                        },
                    ))
                }
                _ => Ok(CtaDataBlockView::VendorSpecific(
                    CtaVendorSpecificBlock::Other {
                        oui,
                        payload: block.payload[3..].to_vec(),
                    },
                )),
            }
        },
        encode: |view| {
            let CtaDataBlockView::VendorSpecific(block) = view else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 3 });
            };
            match block {
                CtaVendorSpecificBlock::Hdmi14b {
                    physical_address,
                    max_tmds_clock_mhz,
                    deep_color_flags,
                    feature_flags,
                    raw,
                } => {
                    let mut payload = vendor_payload_template(raw, [0x03, 0x0C, 0x00])?;
                    if raw.len() < 5 {
                        return Err(ExtensionWriteError::CtaPayloadTooShort {
                            tag: 3,
                            length: raw.len(),
                            minimum: 5,
                        });
                    }
                    write_vendor_byte(&mut payload, raw, 3, physical_address[0], 0)?;
                    write_vendor_byte(&mut payload, raw, 4, physical_address[1], 0)?;
                    write_vendor_rate(
                        &mut payload,
                        raw,
                        6,
                        *max_tmds_clock_mhz,
                        "max_tmds_clock_mhz",
                    )?;
                    write_vendor_byte(&mut payload, raw, 5, *deep_color_flags, 0)?;
                    write_vendor_byte(&mut payload, raw, 7, *feature_flags, 0)?;
                    Ok(CtaDataBlock { tag: 3, payload })
                }
                CtaVendorSpecificBlock::HdmiForum {
                    version,
                    max_tmds_character_rate_mhz,
                    scdc_flags,
                    max_frl_rate,
                    deep_color_420_flags,
                    vrr_flags,
                    vrr_min_hz,
                    vrr_max_hz,
                    dsc_flags,
                    dsc_max_slices,
                    dsc_total_chunk_kbytes,
                    raw,
                } => {
                    let mut payload = vendor_payload_template(raw, [0xD8, 0x5D, 0xC4])?;
                    write_vendor_byte(&mut payload, raw, 3, *version, 1)?;
                    write_vendor_rate(
                        &mut payload,
                        raw,
                        4,
                        *max_tmds_character_rate_mhz,
                        "max_tmds_character_rate_mhz",
                    )?;
                    write_vendor_byte(&mut payload, raw, 5, *scdc_flags, 0)?;
                    if let Some(frl) = *max_frl_rate {
                        if frl > 6 {
                            return Err(ExtensionWriteError::InvalidCtaField {
                                field: "max_frl_rate",
                                value: frl,
                                maximum: 6,
                            });
                        }
                        if raw.len() <= 6 {
                            return Err(ExtensionWriteError::CtaPayloadTooShort {
                                tag: 3,
                                length: raw.len(),
                                minimum: 7,
                            });
                        }
                        payload[6] = (payload[6] & 0x0F) | (frl << 4);
                    } else if raw.len() > 6 && (raw[6] >> 4) != 0 {
                        return Err(ExtensionWriteError::InvalidCtaVendorField {
                            field: "max_frl_rate",
                        });
                    }
                    if *deep_color_420_flags > 0x0F {
                        return Err(ExtensionWriteError::InvalidCtaField {
                            field: "deep_color_420_flags",
                            value: *deep_color_420_flags,
                            maximum: 0x0F,
                        });
                    }
                    if raw.len() <= 6 {
                        if *deep_color_420_flags != 0 {
                            return Err(ExtensionWriteError::CtaPayloadTooShort {
                                tag: 3,
                                length: raw.len(),
                                minimum: 7,
                            });
                        }
                    } else {
                        payload[6] = (payload[6] & 0xF0) | (*deep_color_420_flags & 0x0F);
                    }
                    if let Some(flags) = *vrr_flags {
                        if raw.len() <= 7 {
                            return Err(ExtensionWriteError::CtaPayloadTooShort {
                                tag: 3,
                                length: raw.len(),
                                minimum: 8,
                            });
                        }
                        payload[7] = flags;
                    } else if raw.len() > 7 && raw[7] != 0 {
                        return Err(ExtensionWriteError::InvalidCtaVendorField {
                            field: "vrr_flags",
                        });
                    }
                    if let (Some(min), Some(max)) = (*vrr_min_hz, *vrr_max_hz)
                        && max > 0
                        && u16::from(min) > max
                    {
                        return Err(ExtensionWriteError::InvalidRefreshRateRange {
                            min_refresh_hz: min,
                            max_refresh_hz: max as u8,
                        });
                    }
                    if let Some(min) = *vrr_min_hz {
                        if min > 63 {
                            return Err(ExtensionWriteError::InvalidCtaField {
                                field: "vrr_min_hz",
                                value: min,
                                maximum: 63,
                            });
                        }
                        if raw.len() <= 8 {
                            return Err(ExtensionWriteError::CtaPayloadTooShort {
                                tag: 3,
                                length: raw.len(),
                                minimum: 9,
                            });
                        }
                        payload[8] = (payload[8] & 0xC0) | (min & 0x3F);
                    }
                    if let Some(max) = *vrr_max_hz {
                        if max > 1023 {
                            return Err(ExtensionWriteError::InvalidCtaVendorField {
                                field: "vrr_max_hz",
                            });
                        }
                        if raw.len() <= 9 {
                            return Err(ExtensionWriteError::CtaPayloadTooShort {
                                tag: 3,
                                length: raw.len(),
                                minimum: 10,
                            });
                        }
                        let upper = ((max >> 8) & 0x03) as u8;
                        payload[8] = (payload[8] & 0x3F) | (upper << 6);
                        payload[9] = (max & 0xFF) as u8;
                    }
                    if let Some(flags) = *dsc_flags {
                        if raw.len() <= 10 {
                            return Err(ExtensionWriteError::CtaPayloadTooShort {
                                tag: 3,
                                length: raw.len(),
                                minimum: 11,
                            });
                        }
                        payload[10] = flags;
                    }
                    if let Some(slices) = *dsc_max_slices {
                        if raw.len() <= 11 {
                            return Err(ExtensionWriteError::CtaPayloadTooShort {
                                tag: 3,
                                length: raw.len(),
                                minimum: 12,
                            });
                        }
                        payload[11] = slices;
                    }
                    if let Some(chunks) = *dsc_total_chunk_kbytes {
                        if raw.len() <= 12 {
                            return Err(ExtensionWriteError::CtaPayloadTooShort {
                                tag: 3,
                                length: raw.len(),
                                minimum: 13,
                            });
                        }
                        payload[12] = chunks;
                    }
                    Ok(CtaDataBlock { tag: 3, payload })
                }
                CtaVendorSpecificBlock::AmdFreeSync {
                    version,
                    min_refresh_hz,
                    max_refresh_hz,
                    flags,
                    raw,
                } => {
                    let mut payload = vendor_payload_template(raw, [0x1A, 0x00, 0x00])?;
                    write_vendor_byte(&mut payload, raw, 3, *version, 1)?;
                    write_vendor_byte(&mut payload, raw, 4, *flags, 0)?;
                    write_vendor_optional_byte(
                        &mut payload,
                        raw,
                        5,
                        *min_refresh_hz,
                        "min_refresh_hz",
                    )?;
                    match *max_refresh_hz {
                        Some(max) if *version > 2 && raw.len() > 14 => {
                            if max > 1023 {
                                return Err(ExtensionWriteError::InvalidCtaVendorField {
                                    field: "max_refresh_hz",
                                });
                            }
                            payload[13] = (max & 0xFF) as u8;
                            payload[14] = (payload[14] & 0xFC) | ((max >> 8) & 0x03) as u8;
                        }
                        Some(max) => {
                            if max > u16::from(u8::MAX) {
                                return Err(ExtensionWriteError::InvalidCtaVendorField {
                                    field: "max_refresh_hz",
                                });
                            }
                            write_vendor_optional_byte(
                                &mut payload,
                                raw,
                                6,
                                Some(max as u8),
                                "max_refresh_hz",
                            )?;
                        }
                        None => {
                            write_vendor_optional_byte(
                                &mut payload,
                                raw,
                                6,
                                None,
                                "max_refresh_hz",
                            )?;
                        }
                    }
                    Ok(CtaDataBlock { tag: 3, payload })
                }
                CtaVendorSpecificBlock::DolbyVision { version, raw } => {
                    let mut payload = vendor_payload_template(raw, [0x46, 0xD0, 0x00])?;
                    write_vendor_byte(&mut payload, raw, 3, *version, 0)?;
                    Ok(CtaDataBlock { tag: 3, payload })
                }
                CtaVendorSpecificBlock::Other { oui, payload } => {
                    let mut encoded = Vec::with_capacity(payload.len() + 3);
                    encoded.extend_from_slice(oui);
                    encoded.extend_from_slice(payload);
                    Ok(CtaDataBlock {
                        tag: 3,
                        payload: encoded,
                    })
                }
            }
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::VideoCapability,
        tag: CtaTagRule::Extended(0x00),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::VideoCapability(_))
            )
        },
        decode: |block| {
            let extended_tag = 0x00;
            if block.payload.len() < 2 {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 2,
                });
            }
            let b = block.payload[1];
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::VideoCapability(CtaVideoCapability {
                    selectable_quantization_range_rgb: b & 0x80 != 0,
                    selectable_quantization_range_ycc: b & 0x40 != 0,
                    pt_behavior: (b >> 4) & 0x03,
                    it_behavior: (b >> 2) & 0x03,
                    ce_behavior: b & 0x03,
                }),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VideoCapability(capability)) =
                view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            for (field, value) in [
                ("PT", capability.pt_behavior),
                ("IT", capability.it_behavior),
                ("CE", capability.ce_behavior),
            ] {
                if value > 3 {
                    return Err(ExtensionWriteError::InvalidCtaField {
                        field,
                        value,
                        maximum: 3,
                    });
                }
            }
            let value = u8::from(capability.selectable_quantization_range_rgb) << 7
                | u8::from(capability.selectable_quantization_range_ycc) << 6
                | capability.pt_behavior << 4
                | capability.it_behavior << 2
                | capability.ce_behavior;
            Ok(CtaDataBlock {
                tag: 7,
                payload: vec![0x00, value],
            })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::VendorSpecificVideo,
        tag: CtaTagRule::Extended(0x01),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(_))
            )
        },
        decode: |block| {
            let extended_tag = 0x01;
            if block.payload.len() < 4 {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 4,
                });
            }
            let oui = [block.payload[1], block.payload[2], block.payload[3]];
            let vendor = &block.payload[4..];
            let block = match oui {
                DOLBY_OUI => {
                    if vendor.is_empty() {
                        return Err(ExtensionError::TruncatedExtendedDataBlock {
                            extended_tag,
                            length: block.payload.len(),
                            minimum: 5,
                        });
                    }
                    match (vendor[0] >> 5) & 0x07 {
                        0 => CtaVendorSpecificVideoBlock::DolbyVision(CtaDolbyVisionVsvdb::V0(
                            decode_dolby_vision_v0(&block.payload)?,
                        )),
                        1 => CtaVendorSpecificVideoBlock::DolbyVision(CtaDolbyVisionVsvdb::V1(
                            decode_dolby_vision_v1(&block.payload)?,
                        )),
                        2 => CtaVendorSpecificVideoBlock::DolbyVision(CtaDolbyVisionVsvdb::V2(
                            decode_dolby_vision_v2(&block.payload)?,
                        )),
                        _ => CtaVendorSpecificVideoBlock::Other {
                            oui,
                            payload: vendor.to_vec(),
                        },
                    }
                }
                HDR10_PLUS_OUI => {
                    CtaVendorSpecificVideoBlock::Hdr10Plus(decode_hdr10_plus(&block.payload)?)
                }
                _ => CtaVendorSpecificVideoBlock::Other {
                    oui,
                    payload: vendor.to_vec(),
                },
            };
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::VendorSpecificVideo(block),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(block)) =
                view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            match block {
                CtaVendorSpecificVideoBlock::DolbyVision(vision) => match vision {
                    CtaDolbyVisionVsvdb::V0(block) => encode_dolby_vision_v0(block),
                    CtaDolbyVisionVsvdb::V1(block) => encode_dolby_vision_v1(block),
                    CtaDolbyVisionVsvdb::V2(block) => encode_dolby_vision_v2(block),
                },
                CtaVendorSpecificVideoBlock::Hdr10Plus(block) => encode_hdr10_plus(block),
                CtaVendorSpecificVideoBlock::Other { oui, payload } => {
                    let mut encoded = Vec::with_capacity(payload.len() + 4);
                    encoded.push(CTA_EXT_VENDOR_SPECIFIC_VIDEO);
                    encoded.extend_from_slice(oui);
                    encoded.extend_from_slice(payload);
                    Ok(CtaDataBlock {
                        tag: 7,
                        payload: encoded,
                    })
                }
            }
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::VendorSpecificAudio,
        tag: CtaTagRule::Extended(0x11),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificAudio(_))
            )
        },
        decode: |block| {
            let extended_tag = 0x11;
            if block.payload.len() < 4 {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 4,
                });
            }
            let oui = [block.payload[1], block.payload[2], block.payload[3]];
            let vendor = &block.payload[4..];
            let block = match oui {
                DOLBY_OUI => {
                    CtaVendorSpecificAudioBlock::Dolby(decode_dolby_audio(&block.payload)?)
                }
                _ => CtaVendorSpecificAudioBlock::Other {
                    oui,
                    payload: vendor.to_vec(),
                },
            };
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::VendorSpecificAudio(block),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificAudio(block)) =
                view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            match block {
                CtaVendorSpecificAudioBlock::Dolby(audio) => encode_dolby_audio(audio),
                CtaVendorSpecificAudioBlock::Other { oui, payload } => {
                    let mut encoded = Vec::with_capacity(payload.len() + 4);
                    encoded.push(CTA_EXT_VENDOR_SPECIFIC_AUDIO);
                    encoded.extend_from_slice(oui);
                    encoded.extend_from_slice(payload);
                    Ok(CtaDataBlock {
                        tag: 7,
                        payload: encoded,
                    })
                }
            }
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::VesaDisplayDevice,
        tag: CtaTagRule::Extended(0x02),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::VesaDisplayDevice(_))
            )
        },
        decode: |block| {
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::VesaDisplayDevice(decode_vesa_display_device(
                    &block.payload,
                )?),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VesaDisplayDevice(device)) =
                view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            encode_vesa_display_device(device)
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::Colorimetry,
        tag: CtaTagRule::Extended(0x05),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::Colorimetry(_))
            )
        },
        decode: |block| {
            let extended_tag = 0x05;
            if block.payload.len() < 3 {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 3,
                });
            }
            let b1 = block.payload[1];
            let b2 = block.payload[2];
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::Colorimetry(CtaColorimetry {
                    xvycc601: b1 & 0x01 != 0,
                    xvycc709: b1 & 0x02 != 0,
                    sycc601: b1 & 0x04 != 0,
                    adobe_ycc601: b1 & 0x08 != 0,
                    adobe_rgb: b1 & 0x10 != 0,
                    bt2020_cycc: b1 & 0x20 != 0,
                    bt2020_ycc: b1 & 0x40 != 0,
                    bt2020_rgb: b1 & 0x80 != 0,
                    md_flags: b2,
                }),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::Colorimetry(colorimetry)) =
                view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            let flags = u8::from(colorimetry.xvycc601)
                | u8::from(colorimetry.xvycc709) << 1
                | u8::from(colorimetry.sycc601) << 2
                | u8::from(colorimetry.adobe_ycc601) << 3
                | u8::from(colorimetry.adobe_rgb) << 4
                | u8::from(colorimetry.bt2020_cycc) << 5
                | u8::from(colorimetry.bt2020_ycc) << 6
                | u8::from(colorimetry.bt2020_rgb) << 7;
            Ok(CtaDataBlock {
                tag: 7,
                payload: vec![0x05, flags, colorimetry.md_flags],
            })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::HdrStaticMetadata,
        tag: CtaTagRule::Extended(0x06),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdrStaticMetadata { .. })
            )
        },
        decode: |block| {
            let extended_tag = 0x06;
            if block.payload.len() < 3 {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 3,
                });
            }
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::HdrStaticMetadata {
                    eotf_flags: block.payload[1],
                    metadata_descriptor_flags: block.payload[2],
                    max_luminance: block.payload.get(3).copied(),
                    max_frame_average_luminance: block.payload.get(4).copied(),
                    min_luminance: block.payload.get(5).copied(),
                    raw: block.payload.clone(),
                },
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdrStaticMetadata {
                eotf_flags,
                metadata_descriptor_flags,
                max_luminance,
                max_frame_average_luminance,
                min_luminance,
                raw,
            }) = view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            if raw.len() < 3 || raw.first() != Some(&0x06) {
                return Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                    expected_tag: 0x06,
                    actual_tag: raw.first().copied(),
                    length: raw.len(),
                });
            }
            if max_luminance.is_none()
                && (max_frame_average_luminance.is_some() || min_luminance.is_some())
                || max_frame_average_luminance.is_none() && min_luminance.is_some()
            {
                return Err(ExtensionWriteError::InvalidCtaHdrLuminanceOrder);
            }
            let typed_prefix_length = 3
                + usize::from(max_luminance.is_some())
                + usize::from(max_frame_average_luminance.is_some())
                + usize::from(min_luminance.is_some());
            if raw.len() > 6 && typed_prefix_length < 6 {
                return Err(ExtensionWriteError::InvalidCtaHdrRawTail);
            }
            let raw_prefix_length = raw.len().min(6);
            let mut payload = vec![0x06, *eotf_flags, *metadata_descriptor_flags];
            if let Some(value) = max_luminance {
                payload.push(*value);
            }
            if let Some(value) = max_frame_average_luminance {
                payload.push(*value);
            }
            if let Some(value) = min_luminance {
                payload.push(*value);
            }
            if raw.len() > raw_prefix_length {
                payload.extend_from_slice(&raw[raw_prefix_length..]);
            }
            Ok(CtaDataBlock { tag: 7, payload })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::HdrDynamicMetadata,
        tag: CtaTagRule::Extended(0x07),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdrDynamicMetadata { .. })
            )
        },
        decode: |block| {
            let extended_tag = 0x07;
            let body = &block.payload[1..];
            let mut entries = Vec::new();
            let mut offset = 0;
            let mut index = 0;
            if body.is_empty() {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 2,
                });
            }
            while offset < body.len() {
                if body.len() - offset < 3 {
                    return Err(ExtensionError::TruncatedDynamicHdrMetadataEntry {
                        index,
                        length: body.len() - offset,
                        minimum: 3,
                    });
                }
                let type_len = body[offset] as usize;
                if type_len < 2 {
                    return Err(ExtensionError::InvalidDynamicHdrMetadataLength {
                        index,
                        length: type_len,
                    });
                }
                let entry_end = offset + 1 + type_len;
                if entry_end > body.len() {
                    return Err(ExtensionError::TruncatedDynamicHdrMetadataEntry {
                        index,
                        length: type_len,
                        minimum: body.len() - offset,
                    });
                }
                let metadata_type = u16::from_le_bytes([body[offset + 1], body[offset + 2]]);
                let data = body[offset + 3..entry_end].to_vec();
                let raw = body[offset..entry_end].to_vec();
                entries.push(CtaHdrDynamicMetadataEntry {
                    metadata_type,
                    data,
                    raw,
                });
                offset = entry_end;
                index += 1;
            }
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::HdrDynamicMetadata {
                    entries,
                    raw: block.payload.clone(),
                },
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdrDynamicMetadata {
                entries,
                ..
            }) = view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            let mut payload = vec![0x07];
            for (index, entry) in entries.iter().enumerate() {
                let data_len = entry.data.len();
                let type_len = 2 + data_len;
                if type_len < 2 {
                    return Err(ExtensionWriteError::InvalidHdrDynamicMetadataEntry {
                        index,
                        reason: "entry length below minimum",
                    });
                }
                if (1 + type_len).checked_add(payload.len()).is_none()
                    || payload.len() + 1 + type_len > 0x1F
                {
                    return Err(ExtensionWriteError::InvalidHdrDynamicMetadataEntry {
                        index,
                        reason: "entry overflows block payload",
                    });
                }
                payload.push(type_len as u8);
                payload.extend_from_slice(&entry.metadata_type.to_le_bytes());
                payload.extend_from_slice(&entry.data);
            }
            Ok(CtaDataBlock { tag: 7, payload })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::VideoFormatPreference,
        tag: CtaTagRule::Extended(0x0D),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::VideoFormatPreference(_))
            )
        },
        decode: |block| {
            let extended_tag = 0x0D;
            if block.payload.len() < 2 {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 2,
                });
            }
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::VideoFormatPreference(CtaVideoFormatPreference {
                    svrs: block.payload[1..].to_vec(),
                }),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VideoFormatPreference(
                preference,
            )) = view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            if preference.svrs.is_empty() {
                return Err(ExtensionWriteError::CtaPayloadTooShort {
                    tag: 7,
                    length: 1,
                    minimum: 2,
                });
            }
            let mut payload = Vec::with_capacity(1 + preference.svrs.len());
            payload.push(0x0D);
            payload.extend_from_slice(&preference.svrs);
            Ok(CtaDataBlock { tag: 7, payload })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::Y420Video,
        tag: CtaTagRule::Extended(0x0E),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::Y420Video { .. })
            )
        },
        decode: |block| {
            let extended_tag = 0x0E;
            if block.payload.len() < 2 {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 2,
                });
            }
            let mut modes = Vec::with_capacity(block.payload.len() - 1);
            for (index, &code) in block.payload[1..].iter().enumerate() {
                let vic = code & 0x7F;
                if vic == 0 {
                    return Err(ExtensionError::InvalidVideoCode { index });
                }
                modes.push(CtaVideoMode {
                    vic,
                    native: code & 0x80 != 0,
                });
            }
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::Y420Video { modes },
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::Y420Video { modes }) = view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            if modes.is_empty() {
                return Err(ExtensionWriteError::CtaPayloadTooShort {
                    tag: 7,
                    length: 0,
                    minimum: 1,
                });
            }
            let mut payload = Vec::with_capacity(modes.len() + 1);
            payload.push(0x0E);
            for (index, mode) in modes.iter().enumerate() {
                if !(1..=127).contains(&mode.vic) {
                    return Err(ExtensionWriteError::InvalidCtaVideoCode {
                        index,
                        vic: mode.vic,
                    });
                }
                payload.push(mode.vic | (u8::from(mode.native) << 7));
            }
            Ok(CtaDataBlock { tag: 7, payload })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::Y420CapabilityMap,
        tag: CtaTagRule::Extended(0x0F),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::Y420CapabilityMap { .. })
            )
        },
        decode: |block| {
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::Y420CapabilityMap {
                    raw: block.payload.clone(),
                },
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::Y420CapabilityMap { raw }) =
                view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            if raw.first().copied() != Some(0x0F) {
                return Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                    expected_tag: 0x0F,
                    actual_tag: raw.first().copied(),
                    length: raw.len(),
                });
            }
            Ok(CtaDataBlock {
                tag: 7,
                payload: raw.clone(),
            })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::NativeVideoResolution,
        tag: CtaTagRule::Extended(0x08),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::NativeVideoResolution(_))
            )
        },
        decode: |block| {
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::NativeVideoResolution(decode_native_video_resolution(
                    &block.payload,
                )?),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::NativeVideoResolution(block)) =
                view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            encode_native_video_resolution(block)
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::HdmiAudio,
        tag: CtaTagRule::Extended(0x12),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(_))
            )
        },
        decode: |block| {
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::HdmiAudio(decode_hdmi_audio(&block.payload)?),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(audio)) = view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            encode_hdmi_audio(audio)
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::RoomConfiguration,
        tag: CtaTagRule::Extended(0x13),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::RoomConfiguration(_))
            )
        },
        decode: |block| {
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::RoomConfiguration(decode_room_configuration(
                    &block.payload,
                )?),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::RoomConfiguration(room)) =
                view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            encode_room_configuration(room)
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::SpeakerLocation,
        tag: CtaTagRule::Extended(0x14),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::SpeakerLocation(_))
            )
        },
        decode: |block| {
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::SpeakerLocation(decode_speaker_location(&block.payload)?),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::SpeakerLocation(block)) = view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            encode_speaker_location(block)
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::AdaptiveSync,
        tag: CtaTagRule::Extended(0x1A),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::AdaptiveSync(_))
            )
        },
        decode: |block| {
            let extended_tag = 0x1A;
            if block.payload.len() < 4 {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 4,
                });
            }
            let flags = block.payload[1];
            let min_refresh_hz = block.payload[2];
            let max_refresh_hz = block.payload[3];
            if min_refresh_hz == 0 || max_refresh_hz == 0 || min_refresh_hz > max_refresh_hz {
                return Err(ExtensionError::InvalidRefreshRateRange {
                    min_refresh_hz,
                    max_refresh_hz,
                });
            }
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::AdaptiveSync(CtaAdaptiveSync {
                    flags,
                    min_refresh_hz,
                    max_refresh_hz,
                    raw: block.payload.clone(),
                }),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::AdaptiveSync(adaptive_sync)) =
                view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            if adaptive_sync.raw.len() < 4 || adaptive_sync.raw.first().copied() != Some(0x1A) {
                return Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                    expected_tag: 0x1A,
                    actual_tag: adaptive_sync.raw.first().copied(),
                    length: adaptive_sync.raw.len(),
                });
            }
            if adaptive_sync.min_refresh_hz == 0
                || adaptive_sync.max_refresh_hz == 0
                || adaptive_sync.min_refresh_hz > adaptive_sync.max_refresh_hz
            {
                return Err(ExtensionWriteError::InvalidRefreshRateRange {
                    min_refresh_hz: adaptive_sync.min_refresh_hz,
                    max_refresh_hz: adaptive_sync.max_refresh_hz,
                });
            }
            let mut payload = adaptive_sync.raw.clone();
            payload[1] = adaptive_sync.flags;
            payload[2] = adaptive_sync.min_refresh_hz;
            payload[3] = adaptive_sync.max_refresh_hz;
            Ok(CtaDataBlock { tag: 7, payload })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::InfoFrameDataBlock,
        tag: CtaTagRule::Extended(0x20),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::InfoFrameDataBlock(_))
            )
        },
        decode: |block| {
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::InfoFrameDataBlock(decode_info_frame_data_block(
                    &block.payload,
                )?),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::InfoFrameDataBlock(info)) =
                view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            encode_info_frame_data_block(info)
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::HdmiForumEeodb,
        tag: CtaTagRule::Extended(0x78),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumEeodb(_))
            )
        },
        decode: |block| {
            let extended_tag = 0x78;
            if block.payload.len() < 2 {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 2,
                });
            }
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::HdmiForumEeodb(CtaHdmiForumEeodb {
                    extension_count: block.payload[1],
                    raw: block.payload.clone(),
                }),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumEeodb(eeodb)) = view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            if eeodb.raw.first().copied() != Some(CTA_EXT_HDMI_FORUM_EEODB) {
                return Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                    expected_tag: CTA_EXT_HDMI_FORUM_EEODB,
                    actual_tag: eeodb.raw.first().copied(),
                    length: eeodb.raw.len(),
                });
            }
            if eeodb.raw.len() < 2 {
                return Err(ExtensionWriteError::CtaPayloadTooShort {
                    tag: 7,
                    length: eeodb.raw.len(),
                    minimum: 2,
                });
            }
            let mut payload = eeodb.raw.clone();
            payload[1] = eeodb.extension_count;
            Ok(CtaDataBlock { tag: 7, payload })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::HdmiForumSinkCapability,
        tag: CtaTagRule::Extended(0x79),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSinkCapability(_))
            )
        },
        decode: |block| {
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::HdmiForumSinkCapability(
                    decode_hdmi_forum_sink_capability(&block.payload)?,
                ),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSinkCapability(scdb)) =
                view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            encode_hdmi_forum_sink_capability(scdb)
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::VtdbType7,
        tag: CtaTagRule::Extended(0x22),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType7 { .. })
            )
        },
        decode: |block| {
            let extended_tag = 0x22;
            if block.payload.len() < 22 {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 22,
                });
            }
            let body = &block.payload[1..];
            let declared_extra = usize::from((body[0] & 0x70) >> 4);
            if body.len() < 21 + declared_extra {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 22 + declared_extra,
                });
            }
            let extra = body[21..].to_vec();
            if extra.len() > 7 {
                return Err(ExtensionError::InvalidCtaVtdbLength {
                    extended_tag,
                    length: block.payload.len(),
                    reason: "descriptor tail exceeds 7 bytes",
                });
            }
            let timing_block = DisplayIdDataBlock {
                tag: 0x22,
                revision: 2,
                payload: body[1..21].to_vec(),
            };
            let mut timings = decode_detailed_timings(&timing_block, false)?;
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::VtdbType7 {
                    timing: timings.remove(0),
                    extra,
                },
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType7 { timing, extra }) =
                view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            if extra.len() > 7 {
                return Err(ExtensionWriteError::InvalidCtaVtdbLength {
                    extended_tag: 0x22,
                    length: extra.len(),
                    reason: "descriptor tail exceeds 7 bytes",
                });
            }
            if timing.preferred {
                return Err(ExtensionWriteError::InvalidCtaVtdbLength {
                    extended_tag: 0x22,
                    length: 22 + extra.len(),
                    reason: "preferred flag is not representable in CTA Type VII",
                });
            }
            let timing_bytes = encode_display_id_timing(timing, 0, false, 0x22, 2)?;
            let mut payload = Vec::with_capacity(2 + timing_bytes.len() + extra.len());
            payload.push(0x22);
            payload.push(((extra.len() as u8) << 4) | 2);
            payload.extend_from_slice(&timing_bytes);
            payload.extend_from_slice(extra);
            Ok(CtaDataBlock { tag: 7, payload })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::VtdbType8,
        tag: CtaTagRule::Extended(0x23),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType8(_))
            )
        },
        decode: |block| {
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::VtdbType8(decode_vtdb_type8(&block.payload)?),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType8(block)) = view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            encode_vtdb_type8(block)
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::VtdbTypeX,
        tag: CtaTagRule::Extended(0x2A),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbTypeX { .. })
            )
        },
        decode: |block| {
            let extended_tag = 0x2A;
            let body = &block.payload[1..];
            let Some(&revision) = body.first() else {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 2,
                });
            };
            let size = 6 + usize::from((revision & 0x70) >> 4);
            if !(6..=8).contains(&size) {
                return Err(ExtensionError::InvalidDisplayIdTypeXDescriptorSize {
                    size: size as u8,
                });
            }
            if body.len() < 1 + size {
                return Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag,
                    length: block.payload.len(),
                    minimum: 2 + size,
                });
            }
            if !(body.len() - 1).is_multiple_of(size) {
                return Err(ExtensionError::InvalidCtaVtdbLength {
                    extended_tag,
                    length: block.payload.len(),
                    reason: "Type X payload is not a multiple of its descriptor size",
                });
            }
            let timing_block = DisplayIdDataBlock {
                tag: 0x2A,
                revision,
                payload: body[1..].to_vec(),
            };
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::VtdbTypeX {
                    timings: decode_type_x_timings(&timing_block)?,
                },
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbTypeX { timings }) = view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            let block = DisplayIdDataBlockView::TypeXTiming {
                timings: timings.clone(),
            }
            .to_data_block()?;
            let mut payload = Vec::with_capacity(2 + block.payload.len());
            payload.push(0x2A);
            payload.push(block.revision);
            payload.extend_from_slice(&block.payload);
            Ok(CtaDataBlock { tag: 7, payload })
        },
    },
    CtaCodec {
        kind: CtaDataBlockKind::HdmiForumSbtm,
        tag: CtaTagRule::Extended(0x7A),
        matches_view: |view| {
            matches!(
                view,
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSbtm(_))
            )
        },
        decode: |block| {
            Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::HdmiForumSbtm(decode_hdmi_forum_sbtm(&block.payload)?),
            ))
        },
        encode: |view| {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSbtm(sbtm)) = view
            else {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: 7 });
            };
            encode_hdmi_forum_sbtm(sbtm)
        },
    },
];

fn codec_for_kind(kind: CtaDataBlockKind) -> &'static CtaCodec {
    CTA_CODECS
        .iter()
        .find(|codec| codec.kind == kind)
        .expect("CTA codec table covers every kind")
}

fn codec_for_block(block: &CtaDataBlock) -> Option<&'static CtaCodec> {
    CTA_CODECS.iter().find(|codec| codec.tag.matches(block))
}

fn codec_for_view(view: &CtaDataBlockView) -> Option<&'static CtaCodec> {
    CTA_CODECS.iter().find(|codec| (codec.matches_view)(view))
}

pub(super) fn kind_matches_block(kind: CtaDataBlockKind, block: &CtaDataBlock) -> bool {
    codec_for_kind(kind).tag.matches(block)
}

pub(super) fn decode(block: &CtaDataBlock) -> Result<CtaDataBlockView, ExtensionError> {
    if let Some(codec) = codec_for_block(block) {
        return (codec.decode)(block);
    }
    if block.tag == 7 {
        let Some(&extended_tag) = block.payload.first() else {
            return Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0,
                length: 0,
                minimum: 1,
            });
        };
        return Ok(CtaDataBlockView::Extended(
            CtaExtendedDataBlockView::Unknown {
                extended_tag,
                payload: block.payload[1..].to_vec(),
            },
        ));
    }
    Ok(CtaDataBlockView::Unknown {
        tag: block.tag,
        payload: block.payload.clone(),
    })
}

pub(super) fn encode(view: &CtaDataBlockView) -> Result<CtaDataBlock, ExtensionWriteError> {
    if let Some(codec) = codec_for_view(view) {
        let block = (codec.encode)(view)?;
        return validate_typed_cta_data_block(block);
    }
    match view {
        CtaDataBlockView::Unknown { tag, payload } => validate_typed_cta_data_block(CtaDataBlock {
            tag: *tag,
            payload: payload.clone(),
        }),
        CtaDataBlockView::Extended(CtaExtendedDataBlockView::Unknown {
            extended_tag,
            payload,
        }) => {
            let mut encoded = Vec::with_capacity(payload.len() + 1);
            encoded.push(*extended_tag);
            encoded.extend_from_slice(payload);
            validate_typed_cta_data_block(CtaDataBlock {
                tag: 7,
                payload: encoded,
            })
        }
        _ => Err(ExtensionWriteError::InvalidCtaTag { tag: 7 }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn codec_table_covers_every_kind_and_tag_once() {
        assert_eq!(CTA_CODECS.len(), CtaDataBlockKind::ALL.len());
        let mut kinds = HashSet::new();
        let mut rules = Vec::new();
        for (codec, &kind) in CTA_CODECS.iter().zip(CtaDataBlockKind::ALL.iter()) {
            assert_eq!(codec.kind, kind);
            assert!(kinds.insert(kind));
            assert!(!rules.contains(&codec.tag), "duplicate CTA codec tag rule");
            rules.push(codec.tag);
            assert_eq!(codec_for_kind(kind).tag, codec.tag);
        }
        assert_eq!(kinds.len(), CtaDataBlockKind::ALL.len());
    }
}
