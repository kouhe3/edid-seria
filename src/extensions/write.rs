//! Single writer seam for EDID data-block representability limits.
//!
//! Typed encoders produce raw data blocks. These limits are enforced only
//! when a block is encoded on its own or enters an extension collection:
//! CTA tag/payload/collection limits and DisplayID's standalone header length
//! or extension-collection payload limit.

use super::cta::CtaDataBlock;
use super::{DisplayIdDataBlock, ExtensionWriteError};

const CTA_TAG_MAX: u8 = 0x07;
const CTA_PAYLOAD_MAX: usize = 0x1F;
const CTA_COLLECTION_MAX: usize = 123;

/// Maximum number of data-block bytes that fit in one DisplayID extension.
pub(super) const MAX_DISPLAY_ID_PAYLOAD: usize = 121;
/// Maximum payload length representable by a DisplayID data-block header byte.
const DISPLAY_ID_BLOCK_PAYLOAD_MAX: usize = u8::MAX as usize;

/// A CTA data block proven to fit its header's tag and payload-length fields.
struct ValidatedCtaBlock<'a> {
    tag: u8,
    payload: &'a [u8],
}

impl<'a> ValidatedCtaBlock<'a> {
    fn new(block: &'a CtaDataBlock) -> Result<Self, ExtensionWriteError> {
        if block.tag > CTA_TAG_MAX {
            return Err(ExtensionWriteError::InvalidCtaTag { tag: block.tag });
        }
        if block.payload.len() > CTA_PAYLOAD_MAX {
            return Err(ExtensionWriteError::CtaPayloadTooLong {
                length: block.payload.len(),
                maximum: CTA_PAYLOAD_MAX,
            });
        }
        Ok(Self {
            tag: block.tag,
            payload: &block.payload,
        })
    }

    fn encoded_len(&self) -> usize {
        1 + self.payload.len()
    }

    fn write_into(&self, out: &mut Vec<u8>) {
        out.push((self.tag << 5) | self.payload.len() as u8);
        out.extend_from_slice(self.payload);
    }
}

/// Encode one CTA data block after validating its representability.
pub(super) fn encode_cta_block(block: &CtaDataBlock) -> Result<Vec<u8>, ExtensionWriteError> {
    let validated = ValidatedCtaBlock::new(block)?;
    let mut encoded = Vec::with_capacity(validated.encoded_len());
    validated.write_into(&mut encoded);
    Ok(encoded)
}

/// Encode a CTA data-block collection after validating its limits once.
pub(super) fn encode_cta_collection(
    blocks: &[CtaDataBlock],
) -> Result<Vec<u8>, ExtensionWriteError> {
    let mut validated = Vec::with_capacity(blocks.len());
    let mut total = 0usize;
    for block in blocks {
        let block = ValidatedCtaBlock::new(block)?;
        total = total.saturating_add(block.encoded_len());
        validated.push(block);
    }
    if total > CTA_COLLECTION_MAX {
        return Err(ExtensionWriteError::CtaDataBlocksTooLong {
            length: total,
            maximum: CTA_COLLECTION_MAX,
        });
    }

    let mut collection = Vec::with_capacity(total);
    for block in validated {
        block.write_into(&mut collection);
    }
    Ok(collection)
}

/// Encode one DisplayID data block after validating its header payload field.
pub(super) fn encode_display_id_block(
    block: &DisplayIdDataBlock,
) -> Result<Vec<u8>, ExtensionWriteError> {
    if block.payload.len() > DISPLAY_ID_BLOCK_PAYLOAD_MAX {
        return Err(ExtensionWriteError::DisplayIdPayloadTooLong {
            length: block.payload.len(),
            maximum: DISPLAY_ID_BLOCK_PAYLOAD_MAX,
        });
    }
    let mut encoded = Vec::with_capacity(block.payload.len() + 3);
    encoded.extend_from_slice(&[block.tag, block.revision, block.payload.len() as u8]);
    encoded.extend_from_slice(&block.payload);
    Ok(encoded)
}

/// Encode a DisplayID data-block collection after validating its total size.
pub(super) fn encode_display_id_collection(
    blocks: &[DisplayIdDataBlock],
) -> Result<Vec<u8>, ExtensionWriteError> {
    let total = blocks.iter().fold(0usize, |total, block| {
        total.saturating_add(3).saturating_add(block.payload.len())
    });
    if total > MAX_DISPLAY_ID_PAYLOAD {
        return Err(ExtensionWriteError::DisplayIdPayloadTooLong {
            length: total,
            maximum: MAX_DISPLAY_ID_PAYLOAD,
        });
    }

    let mut payload = Vec::with_capacity(total);
    for block in blocks {
        // The collection total fits in 121 bytes, so each payload fits its u8 field.
        payload.extend_from_slice(&[block.tag, block.revision, block.payload.len() as u8]);
        payload.extend_from_slice(&block.payload);
    }
    Ok(payload)
}
