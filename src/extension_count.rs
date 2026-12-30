//! Single owner for the HDMI Forum EEODB extension-count rule.
//!
//! HDMI 2.1 displays may place an HDMI Forum EEODB data block as the first
//! data block of the first extension block. Its count byte overrides the
//! legacy extension-count byte (126) in the base block; while an override is
//! present, the legacy byte is written as `1`. Parsing, validation, extension
//! mutation, and serialization all read and write that rule through this
//! module.

use crate::edid::EdidBlock;

/// Base-block byte holding the legacy extension count.
const BASE_EXTENSION_COUNT_BYTE: usize = 126;
/// Offset of the leading EEODB data block in a CTA extension block.
const EEODB_DATA_BLOCK_OFFSET: usize = 4;
/// CTA extended-tag data-block header for a 2-byte payload (`0xE0 | 2`).
const EEODB_DATA_BLOCK_HEADER: u8 = 0xE2;
/// HDMI Forum extended tag for the EEODB data block.
const EEODB_EXTENDED_TAG: u8 = 0x78;
/// Legacy base-block count written when the EEODB override is present.
const OVERRIDE_BASE_COUNT: u8 = 1;

/// Return the raw offset of a valid leading HDMI Forum EEODB data block.
fn eeodb_offset(block: &[u8]) -> Option<usize> {
    if block.len() < 128 || block[0] != 0x02 || block[1] < 3 {
        return None;
    }
    let dtd_offset = block[2] as usize;
    if dtd_offset != 0 && !(7..=127).contains(&dtd_offset) {
        return None;
    }
    // HDMI 2.1 requires a single EEODB as the first data block of Block 1:
    // header 0xE2 (extended tag, length 2), extended tag 0x78, then the count.
    if block[EEODB_DATA_BLOCK_OFFSET] == EEODB_DATA_BLOCK_HEADER
        && block[EEODB_DATA_BLOCK_OFFSET + 1] == EEODB_EXTENDED_TAG
    {
        return Some(EEODB_DATA_BLOCK_OFFSET);
    }
    None
}

/// Read the extension count declared by a leading HDMI Forum EEODB block.
pub(crate) fn eeodb_block_count(block: &[u8]) -> Option<u8> {
    eeodb_offset(block).map(|offset| block[offset + 2])
}

/// Whether an extension block carries a valid leading HDMI Forum EEODB.
pub(crate) fn has_eeodb_override(block: &EdidBlock) -> bool {
    eeodb_offset(&block.raw).is_some()
}

/// Derive the effective extension count from base byte 126 and Block 1.
///
/// A zero legacy count means "no extensions" and never consults the EEODB.
/// Otherwise a valid EEODB in Block 1 overrides the legacy count.
pub(crate) fn effective_extension_count(
    base_count: u8,
    first_extension_raw: Option<&[u8]>,
) -> usize {
    if base_count == 0 {
        return 0;
    }
    first_extension_raw
        .and_then(eeodb_block_count)
        .map_or(base_count as usize, usize::from)
}

/// Write `count` into an extension block's leading EEODB and fix its checksum.
pub(crate) fn set_eeodb_block_count(block: &mut EdidBlock, count: u8) -> bool {
    let Some(offset) = eeodb_offset(&block.raw) else {
        return false;
    };
    block.raw[offset + 2] = count;
    block.update_checksum();
    true
}

/// Synchronize the base extension count and every extension's EEODB count.
///
/// When Block 1 has a leading EEODB, base byte 126 is written as `1`;
/// otherwise it is written as the total extension count. Every extension
/// block with a valid leading EEODB gets its count byte updated to the total
/// extension count so reordering it into Block 1 keeps it accurate.
pub(crate) fn sync_extension_counts(base: &mut EdidBlock, extensions: &mut [EdidBlock]) {
    let count = extensions.len() as u8;
    let has_override = extensions.first().is_some_and(has_eeodb_override);
    base.raw[BASE_EXTENSION_COUNT_BYTE] = if has_override {
        OVERRIDE_BASE_COUNT
    } else {
        count
    };
    base.update_checksum();
    for extension in extensions {
        extension.set_cta_hdmi_forum_extension_count(count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edid::{Edid, EdidBlock};
    use crate::error::{EdidError, SerializeError};
    use crate::extensions::CtaDataBlock;
    use crate::serialize::serialize_resolutions_checked;

    fn base_block(extension_count: u8) -> EdidBlock {
        let mut base = EdidBlock::new_default();
        base.raw[126] = extension_count;
        base.update_checksum();
        base
    }

    fn cta(blocks: &[CtaDataBlock]) -> EdidBlock {
        EdidBlock::from_cta_data_blocks(3, blocks).unwrap()
    }

    fn clean_cta() -> EdidBlock {
        cta(&[])
    }

    fn eeodb_cta(count: u8) -> EdidBlock {
        cta(&[CtaDataBlock {
            tag: 7,
            payload: vec![0x78, count],
        }])
    }

    fn with_dtd_offset(mut block: EdidBlock, dtd_offset: u8) -> EdidBlock {
        block.raw[2] = dtd_offset;
        block.update_checksum();
        block
    }

    fn concatenate(base: &EdidBlock, extensions: &[EdidBlock]) -> Vec<u8> {
        let mut bytes = Vec::with_capacity((extensions.len() + 1) * 128);
        bytes.extend_from_slice(base.as_bytes());
        for extension in extensions {
            bytes.extend_from_slice(extension.as_bytes());
        }
        bytes
    }

    #[test]
    fn eeodb_read_checks_cta_revision_and_offset_layout() {
        let normal = eeodb_cta(2);
        assert_eq!(eeodb_block_count(&normal.raw), Some(2));
        assert!(has_eeodb_override(&normal));

        let offset_zero = with_dtd_offset(normal.clone(), 0);
        assert_eq!(eeodb_block_count(&offset_zero.raw), Some(2));
        let offset_seven = with_dtd_offset(normal.clone(), 7);
        assert_eq!(eeodb_block_count(&offset_seven.raw), Some(2));
        let offset_six = with_dtd_offset(normal.clone(), 6);
        assert_eq!(eeodb_block_count(&offset_six.raw), None);

        let mut old_revision = normal.clone();
        old_revision.raw[1] = 2;
        old_revision.update_checksum();
        assert_eq!(eeodb_block_count(&old_revision.raw), None);
        assert!(!has_eeodb_override(&old_revision));

        let mut not_cta = normal.clone();
        not_cta.raw[0] = 0x70;
        not_cta.update_checksum();
        assert_eq!(eeodb_block_count(&not_cta.raw), None);

        let misplaced = cta(&[
            CtaDataBlock {
                tag: 2,
                payload: vec![16],
            },
            CtaDataBlock {
                tag: 7,
                payload: vec![0x78, 2],
            },
        ]);
        assert_eq!(eeodb_block_count(&misplaced.raw), None);
        assert!(!has_eeodb_override(&misplaced));
    }

    #[test]
    fn effective_count_applies_zero_base_gate_before_override() {
        let override_block = eeodb_cta(2);
        assert_eq!(effective_extension_count(0, Some(&override_block.raw)), 0);
        assert_eq!(effective_extension_count(1, Some(&override_block.raw)), 2);
        assert_eq!(effective_extension_count(3, Some(&override_block.raw)), 2);
        assert_eq!(effective_extension_count(2, None), 2);

        let plain = clean_cta();
        assert_eq!(effective_extension_count(2, Some(&plain.raw)), 2);
        let mut rev2 = override_block.clone();
        rev2.raw[1] = 2;
        rev2.update_checksum();
        assert_eq!(effective_extension_count(3, Some(&rev2.raw)), 3);
    }

    #[test]
    fn sync_writes_override_base_marker_and_all_eeodb_counts() {
        let mut base = base_block(9);
        let mut extensions = vec![eeodb_cta(9), eeodb_cta(7), clean_cta()];
        sync_extension_counts(&mut base, &mut extensions);

        assert_eq!(base.raw[126], 1);
        assert_eq!(
            base.as_bytes()
                .iter()
                .fold(0u8, |sum, byte| sum.wrapping_add(*byte)),
            0
        );
        assert_eq!(eeodb_block_count(&extensions[0].raw), Some(3));
        assert_eq!(eeodb_block_count(&extensions[1].raw), Some(3));
        assert_eq!(eeodb_block_count(&extensions[2].raw), None);
        for extension in &extensions {
            assert_eq!(
                extension
                    .as_bytes()
                    .iter()
                    .fold(0u8, |sum, byte| sum.wrapping_add(*byte)),
                0
            );
        }

        let mut plain_base = base_block(9);
        let mut plain_extensions = vec![clean_cta(), eeodb_cta(9)];
        sync_extension_counts(&mut plain_base, &mut plain_extensions);
        assert_eq!(plain_base.raw[126], 2);
        assert_eq!(eeodb_block_count(&plain_extensions[1].raw), Some(2));
    }

    #[test]
    fn parse_validate_serialize_and_sync_agree_on_eeodb_rule() {
        let plain = clean_cta();
        let override_count = |count: u8| eeodb_cta(count);
        let mut rev2 = eeodb_cta(2);
        rev2.raw[1] = 2;
        rev2.update_checksum();
        let misplaced = cta(&[
            CtaDataBlock {
                tag: 2,
                payload: vec![16],
            },
            CtaDataBlock {
                tag: 7,
                payload: vec![0x78, 2],
            },
        ]);

        let first_extensions: Vec<(&str, EdidBlock)> = vec![
            ("clean", plain.clone()),
            ("override-0", override_count(0)),
            ("override-1", override_count(1)),
            ("override-2", override_count(2)),
            ("override-3", override_count(3)),
            ("cta-rev2", rev2),
            ("misplaced", misplaced),
        ];

        for (name, first_extension) in &first_extensions {
            for base_count in [0u8, 1, 2, 3] {
                for actual in [0usize, 1, 2] {
                    let base = base_block(base_count);
                    let mut extensions = Vec::new();
                    if actual > 0 {
                        extensions.push(first_extension.clone());
                    }
                    while extensions.len() < actual {
                        extensions.push(plain.clone());
                    }
                    let declared = effective_extension_count(
                        base_count,
                        extensions.first().map(|extension| extension.raw.as_slice()),
                    );
                    let bytes = concatenate(&base, &extensions);

                    match Edid::from_bytes(&bytes) {
                        Ok(parsed) => {
                            assert_eq!(
                                declared, actual,
                                "from_bytes accepted {} base={base_count} actual={actual}",
                                name
                            );
                            assert_eq!(parsed.extensions, extensions);
                            assert!(parsed.validate().is_ok());
                        }
                        Err(error) => {
                            assert_eq!(
                                error,
                                EdidError::ExtensionCountMismatch { declared, actual },
                                "from_bytes error {} base={base_count} actual={actual}",
                                name
                            );
                        }
                    }

                    let candidate = Edid {
                        base: base.clone(),
                        extensions: extensions.clone(),
                    };
                    let validate_result = candidate.validate();
                    if declared == actual {
                        assert!(
                            validate_result.is_ok(),
                            "{name} base={base_count} actual={actual}"
                        );
                    } else {
                        assert_eq!(
                            validate_result,
                            Err(EdidError::ExtensionCountMismatch { declared, actual }),
                            "{name} base={base_count} actual={actual}"
                        );
                    }

                    let serialize_result = serialize_resolutions_checked(Some(&bytes), &[]);
                    if declared == actual {
                        let serialized =
                            serialize_result.expect("matching EEODB sequence must serialize");
                        let reparsed = Edid::from_bytes(&serialized.bytes).unwrap();
                        assert_eq!(reparsed.validate(), Ok(()));
                    } else {
                        assert_eq!(
                            serialize_result,
                            Err(SerializeError::ExtensionCountMismatch { declared, actual }),
                            "{name} base={base_count} actual={actual}"
                        );
                    }

                    let mut synced_base = base.clone();
                    let mut synced_extensions = extensions.clone();
                    sync_extension_counts(&mut synced_base, &mut synced_extensions);
                    let expected_base = if synced_extensions.first().is_some_and(has_eeodb_override)
                    {
                        1
                    } else {
                        actual as u8
                    };
                    assert_eq!(synced_base.raw[126], expected_base);
                    for extension in &synced_extensions {
                        if let Some(count) = eeodb_block_count(&extension.raw) {
                            assert_eq!(count, actual as u8);
                        }
                    }
                    assert_eq!(
                        Edid {
                            base: synced_base,
                            extensions: synced_extensions,
                        }
                        .validate(),
                        Ok(())
                    );
                }
            }
        }

        // Mutators route through the same rule: EEODB presence moves with
        // extension 0, and the base count tracks sync.
        let mut edid = Edid {
            base: base_block(1),
            extensions: vec![eeodb_cta(3), plain.clone(), plain.clone()],
        };
        assert_eq!(edid.validate(), Ok(()));

        edid.insert_extension(3, plain.clone()).unwrap();
        assert_eq!(edid.base.raw[126], 1);
        assert_eq!(eeodb_block_count(&edid.extensions[0].raw), Some(4));
        assert_eq!(edid.validate(), Ok(()));

        edid.move_extension(0, 1).unwrap();
        assert_eq!(edid.base.raw[126], 4);
        assert_eq!(eeodb_block_count(&edid.extensions[1].raw), Some(4));
        assert_eq!(edid.validate(), Ok(()));

        edid.move_extension(1, 0).unwrap();
        assert_eq!(edid.base.raw[126], 1);
        assert_eq!(eeodb_block_count(&edid.extensions[0].raw), Some(4));
        assert_eq!(edid.validate(), Ok(()));

        edid.replace_extension(0, plain.clone()).unwrap();
        assert_eq!(edid.base.raw[126], 4);
        assert_eq!(edid.validate(), Ok(()));

        edid.replace_extension(0, eeodb_cta(0)).unwrap();
        assert_eq!(edid.base.raw[126], 1);
        assert_eq!(eeodb_block_count(&edid.extensions[0].raw), Some(4));
        assert_eq!(edid.validate(), Ok(()));

        edid.remove_extension(0).unwrap();
        assert_eq!(edid.base.raw[126], 3);
        assert_eq!(edid.validate(), Ok(()));
    }
}
