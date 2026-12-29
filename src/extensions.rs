//! Read-only views for EDID extension blocks, including selected CTA data blocks.

use crate::edid::EdidBlock;

mod cta;

pub use cta::{
    CtaAdaptiveSync, CtaAudioDescriptor, CtaAudioFormat, CtaColorimetry, CtaDataBlock,
    CtaDataBlockView, CtaDolbyAudio, CtaDolbyVisionChromaticity, CtaDolbyVisionDeepColor,
    CtaDolbyVisionInterface, CtaDolbyVisionV0, CtaDolbyVisionV1, CtaDolbyVisionV2,
    CtaDolbyVisionVsvdb, CtaExtendedDataBlockView, CtaHdmiAudio, CtaHdmiAudio3dLayout,
    CtaHdmiAudio3dSpeakerAllocation, CtaHdmiForumEeodb, CtaHdmiForumSbtm,
    CtaHdmiForumSinkCapability, CtaHdr10PlusVsvdb, CtaHdrDynamicMetadataEntry, CtaHeader,
    CtaInfoFrameDataBlock, CtaInfoFrameEntry, CtaNativeVideoResolution,
    CtaNativeVideoResolutionImageSize, CtaRoomConfiguration, CtaSbtmBrightness,
    CtaSbtmChromaticities, CtaSbtmChromaticityPoint, CtaSbtmDrdm, CtaSbtmGamut, CtaSbtmGrdmSupport,
    CtaSbtmHgigDrdm, CtaSbtmTonePoint, CtaSpeakerAllocation, CtaSpeakerCoordinates,
    CtaSpeakerLocation, CtaSpeakerLocationDataBlock, CtaVendorSpecificAudioBlock,
    CtaVendorSpecificBlock, CtaVendorSpecificVideoBlock, CtaVesaAnalogInterface,
    CtaVesaChromaticity, CtaVesaContentProtection, CtaVesaDefaultOrientation, CtaVesaDisplayDevice,
    CtaVesaDisplayInterface, CtaVesaDithering, CtaVesaFrameRateConversion,
    CtaVesaRotationCapability, CtaVesaScanDirection, CtaVesaSubpixelLayout,
    CtaVesaZeroPixelLocation, CtaVideoCapability, CtaVideoFormatPreference,
    CtaVideoFormatPreferenceReference, CtaVideoMode, CtaVtdbType8, CtaY420Support,
};

/// Recognized kind of an EDID extension block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtensionKind {
    /// CTA-861 extension with its revision.
    Cta861 {
        /// CTA extension revision.
        revision: u8,
    },
    /// DisplayID extension with its version byte.
    DisplayId {
        /// DisplayID version byte.
        version: u8,
    },
    /// Unknown extension tag, preserved as raw bytes.
    Unknown {
        /// Extension tag byte.
        tag: u8,
    },
}

impl ExtensionKind {
    /// Return the CTA-861 revision when this is a CTA extension.
    #[must_use]
    pub const fn cta_revision(self) -> Option<u8> {
        match self {
            Self::Cta861 { revision } => Some(revision),
            _ => None,
        }
    }

    /// Return the DisplayID version when this is a DisplayID extension.
    #[must_use]
    pub const fn display_id_version(self) -> Option<u8> {
        match self {
            Self::DisplayId { version } => Some(version),
            _ => None,
        }
    }

    /// Return the raw extension tag when this is an unknown extension.
    #[must_use]
    pub const fn unknown_tag(self) -> Option<u8> {
        match self {
            Self::Unknown { tag } => Some(tag),
            _ => None,
        }
    }
}

/// Parsed DisplayID base-section header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayIdHeader {
    /// DisplayID structure revision byte.
    pub revision: u8,
    /// Number of bytes occupied by data blocks after the four-byte header.
    pub payload_length: usize,
    /// Product type in DisplayID 1.x, or primary use case in 2.x.
    pub product_type_or_primary_use: u8,
    /// Number of following DisplayID extension sections.
    pub extension_count: u8,
}

/// A DisplayID data block with its header fields and uninterpreted payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdDataBlock {
    /// DisplayID data-block tag.
    pub tag: u8,
    /// DisplayID data-block revision.
    pub revision: u8,
    /// Data-block payload without the three-byte header.
    pub payload: Vec<u8>,
}

/// Aspect ratio of a DisplayID Type I/VII detailed timing (byte 3 bits 3:0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdAspectRatio {
    /// 1:1.
    OneToOne,
    /// 5:4.
    FiveToFour,
    /// 4:3.
    FourToThree,
    /// 15:9.
    FifteenToNine,
    /// 16:9.
    SixteenToNine,
    /// 16:10.
    SixteenToTen,
    /// 64:27.
    SixtyFourToTwentySeven,
    /// 256:135.
    TwoHundredFiftySixToOneThirtyFive,
    /// Value 8: derive the ratio from the active image size.
    Calculated,
    /// Reserved value (9..=15), preserved verbatim.
    Reserved(u8),
}

impl DisplayIdAspectRatio {
    const fn from_nibble(value: u8) -> Self {
        match value {
            0 => Self::OneToOne,
            1 => Self::FiveToFour,
            2 => Self::FourToThree,
            3 => Self::FifteenToNine,
            4 => Self::SixteenToNine,
            5 => Self::SixteenToTen,
            6 => Self::SixtyFourToTwentySeven,
            7 => Self::TwoHundredFiftySixToOneThirtyFive,
            8 => Self::Calculated,
            v => Self::Reserved(v),
        }
    }
    const fn nibble(self) -> u8 {
        match self {
            Self::OneToOne => 0,
            Self::FiveToFour => 1,
            Self::FourToThree => 2,
            Self::FifteenToNine => 3,
            Self::SixteenToNine => 4,
            Self::SixteenToTen => 5,
            Self::SixtyFourToTwentySeven => 6,
            Self::TwoHundredFiftySixToOneThirtyFive => 7,
            Self::Calculated => 8,
            Self::Reserved(v) => v & 0x0F,
        }
    }
}

/// Stereoscopic 3D mode of a DisplayID Type I/VII detailed timing (byte 3 bits 6:5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdStereo3d {
    /// Mono timing.
    Mono,
    /// 3D stereo timing.
    Stereo3d,
    /// Mono or 3D stereo depending on user action.
    UserAction,
    /// Reserved.
    Reserved,
}

impl DisplayIdStereo3d {
    const fn from_bits(value: u8) -> Self {
        match value & 0x03 {
            0 => Self::Mono,
            1 => Self::Stereo3d,
            2 => Self::UserAction,
            _ => Self::Reserved,
        }
    }
    const fn bits(self) -> u8 {
        match self {
            Self::Mono => 0,
            Self::Stereo3d => 1,
            Self::UserAction => 2,
            Self::Reserved => 3,
        }
    }
}

/// One DisplayID detailed timing entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayIdDetailedTiming {
    /// Pixel clock in kHz.
    pub pixel_clock_khz: u32,
    /// Active horizontal pixels.
    pub h_active: u32,
    /// Horizontal blanking pixels.
    pub h_blank: u32,
    /// Horizontal sync offset in pixels.
    pub h_sync_offset: u32,
    /// Horizontal sync width in pixels.
    pub h_sync_width: u32,
    /// Active vertical lines.
    pub v_active: u32,
    /// Vertical blanking lines.
    pub v_blank: u32,
    /// Vertical sync offset in lines.
    pub v_sync_offset: u32,
    /// Vertical sync width in lines.
    pub v_sync_width: u32,
    /// Horizontal sync polarity.
    pub h_sync_positive: bool,
    /// Vertical sync polarity.
    pub v_sync_positive: bool,
    /// Aspect ratio (byte 3 bits 3:0).
    pub aspect_ratio: DisplayIdAspectRatio,
    /// Whether the timing is interlaced (byte 3 bit 4).
    pub interlaced: bool,
    /// Stereoscopic 3D mode (byte 3 bits 6:5).
    pub stereo_3d: DisplayIdStereo3d,
    /// Preferred timing (byte 3 bit 7, block revision < 2).
    pub preferred: bool,
    /// YCbCr 4:2:0 support (byte 3 bit 7, block revision >= 2).
    pub ycbcr420: bool,
}

/// One DisplayID Type II compressed timing entry (tag `0x04`, 11 bytes).
///
/// Horizontal fields use an 8-pixel granule (`8 + 8 * mantissa`); vertical
/// fields use a 1-line granule (`1 + mantissa`). Back porches are derived as
/// `blank - sync_offset - sync_width` and are not stored. The stored values
/// are kept as decoded from the wire (interlaced timings are not halved),
/// matching the Type I/VII detailed timing view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayIdType2Timing {
    /// Pixel clock in kHz (multiple of 10; wire unit is 10 kHz).
    pub pixel_clock_khz: u32,
    /// Active horizontal pixels (`8 + 8 *` 9-bit mantissa).
    pub h_active: u32,
    /// Horizontal blanking pixels (`8 + 8 *` 7-bit mantissa).
    pub h_blank: u32,
    /// Horizontal sync offset (front porch) in pixels (4-bit mantissa).
    pub h_sync_offset: u32,
    /// Horizontal sync width in pixels (4-bit mantissa).
    pub h_sync_width: u32,
    /// Active vertical lines (`1 +` 12-bit mantissa).
    pub v_active: u32,
    /// Vertical blanking lines (`1 +` 8-bit mantissa).
    pub v_blank: u32,
    /// Vertical sync offset (front porch) in lines (4-bit mantissa).
    pub v_sync_offset: u32,
    /// Vertical sync width in lines (4-bit mantissa).
    pub v_sync_width: u32,
    /// Horizontal sync polarity (byte 3 bit 3).
    pub h_sync_positive: bool,
    /// Vertical sync polarity (byte 3 bit 2).
    pub v_sync_positive: bool,
    /// Whether the timing is interlaced (byte 3 bit 4).
    pub interlaced: bool,
    /// Stereoscopic 3D mode (byte 3 bits 6:5).
    pub stereo_3d: DisplayIdStereo3d,
    /// Preferred timing (byte 3 bit 7).
    pub preferred: bool,
}

/// One DisplayID Type III short timing entry (tag `0x05`, 3 bytes).
///
/// Only the active width, aspect ratio, CVT formula, refresh rate, and
/// flags are stored; the active height and full blanking are derived via
/// [`Self::v_active`] and [`Self::to_detailed_timing`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayIdType3Timing {
    /// Active horizontal pixels (`8 + 8 *` 8-bit mantissa, 8..=2048).
    pub h_active: u32,
    /// Aspect ratio code (byte 0 bits 3:0).
    pub aspect_ratio: DisplayIdAspectRatio,
    /// Raw CVT formula bits (byte 0 bits 6:4): 0 = standard blanking,
    /// 1 = reduced blanking; values above 1 are reserved and preserved.
    pub cvt_formula: u8,
    /// Vertical refresh rate in Hz (1..=128; wire stores rate - 1 in 7 bits).
    pub refresh_hz: u16,
    /// Whether the timing is interlaced (byte 2 bit 7).
    pub interlaced: bool,
    /// Preferred timing (byte 0 bit 7).
    pub preferred: bool,
}

impl DisplayIdType3Timing {
    /// Whether the CVT formula bits select reduced blanking (value 1).
    #[must_use]
    pub const fn is_reduced_blanking(&self) -> bool {
        self.cvt_formula == 1
    }

    /// Active vertical lines derived from `h_active` and the aspect ratio.
    ///
    /// Returns `None` for undefined/reserved aspect ratios and when the
    /// derivation does not yield a whole number of lines.
    #[must_use]
    pub fn v_active(&self) -> Option<u32> {
        let (width, height) = display_id_aspect_parts(self.aspect_ratio)?;
        let scaled = self.h_active.checked_mul(height)?;
        let lines = scaled / width;
        (lines > 0 && scaled % width == 0).then_some(lines)
    }

    /// Expand to a full detailed timing via the crate CVT computation.
    ///
    /// Returns `None` when the aspect ratio cannot derive a height or the
    /// CVT formula bits are reserved (above 1).
    #[must_use]
    pub fn to_detailed_timing(&self) -> Option<crate::timing::DetailedTiming> {
        let formula = match self.cvt_formula {
            0 => crate::timing::TimingFormula::CVT,
            1 => crate::timing::TimingFormula::CVTRB,
            _ => return None,
        };
        crate::timing::compute_cvt(
            self.h_active,
            self.v_active()?,
            f64::from(self.refresh_hz),
            formula,
        )
    }
}

/// One DisplayID Type V short timing entry (tag `0x11`, 7 bytes).
///
/// Type V supersedes Type III with absolute active dimensions, a full-byte
/// refresh field, and CVT reduced-blanking formulas only. The layout follows
/// the Linux `edid-decode` Type V reader (7-byte descriptor with byte 1
/// unused); the Wikipedia descriptor table lists the same fields one byte
/// early while its block header also states N x 7, so byte 1 and option bits
/// 3:2 are treated as reserved and preserved verbatim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayIdType5Timing {
    /// Active horizontal pixels (16-bit stored value plus 1).
    pub h_active: u32,
    /// Active vertical lines (16-bit stored value plus 1).
    pub v_active: u32,
    /// Vertical refresh rate in Hz (1..=256; wire stores rate - 1).
    pub v_refresh_hz: u16,
    /// Timing formula bits (byte 0 bits 1:0): 0 = CVT-RB2, 1 = CVT-RB;
    /// values 2..=3 are reserved and preserved. Unlike
    /// [`DisplayIdFormulaTiming::formula`], value 2 does not mean CVT-R2.
    pub formula: u8,
    /// Whether the NTSC refresh rate x (1000/1001) variant is supported.
    pub ntsc_refresh: bool,
    /// Stereoscopic 3D mode (byte 0 bits 6:5).
    pub stereo_3d: DisplayIdStereo3d,
    /// Preferred timing (byte 0 bit 7).
    pub preferred: bool,
    /// Reserved option bits (byte 0 bits 3:2), 0..=3; use 0 for new timings.
    /// Preserved verbatim so parsed payloads re-encode byte-exactly.
    pub reserved_bits: u8,
    /// Reserved descriptor byte 1; use 0 for new timings. Preserved verbatim
    /// so parsed payloads re-encode byte-exactly.
    pub reserved_byte: u8,
}

/// Width/height ratio parts for a DisplayID aspect ratio code, if defined.
fn display_id_aspect_parts(aspect_ratio: DisplayIdAspectRatio) -> Option<(u32, u32)> {
    Some(match aspect_ratio {
        DisplayIdAspectRatio::OneToOne => (1, 1),
        DisplayIdAspectRatio::FiveToFour => (5, 4),
        DisplayIdAspectRatio::FourToThree => (4, 3),
        DisplayIdAspectRatio::FifteenToNine => (15, 9),
        DisplayIdAspectRatio::SixteenToNine => (16, 9),
        DisplayIdAspectRatio::SixteenToTen => (16, 10),
        DisplayIdAspectRatio::SixtyFourToTwentySeven => (64, 27),
        DisplayIdAspectRatio::TwoHundredFiftySixToOneThirtyFive => (256, 135),
        DisplayIdAspectRatio::Calculated | DisplayIdAspectRatio::Reserved(_) => return None,
    })
}

/// Optional aspect/size segment of a DisplayID Type VI timing (bytes 14..16).
///
/// Present only in the 17-byte form of a Type VI descriptor (bit 22 of the
/// pixel-clock field). The adaptive aspect multiplier is
/// `aspect_multiplier_raw * 3 / 256` times the vertical size, and the size
/// multiplier is `size_multiplier_minus1 + 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayIdType6SizeInfo {
    /// Raw adaptive aspect multiplier byte (byte 14).
    pub aspect_multiplier_raw: u8,
    /// Stored vertical size (12 bits, byte 15 and byte 16 low nibble).
    pub vertical_size_stored: u16,
    /// Stored size multiplier minus 1 (byte 16 high nibble).
    pub size_multiplier_minus1: u8,
}

impl DisplayIdType6SizeInfo {
    /// Vertical image size in millimetres:
    /// `(size_multiplier_minus1 + 1) * (vertical_size_stored + 1)`.
    #[must_use]
    pub const fn vertical_size_mm(&self) -> u32 {
        (self.size_multiplier_minus1 as u32 + 1) * (self.vertical_size_stored as u32 + 1)
    }

    /// Horizontal image size in millimetres (integer-truncated):
    /// `vertical_size_mm * aspect_multiplier_raw * 3 / 256`.
    #[must_use]
    pub const fn horizontal_size_mm(&self) -> u32 {
        self.vertical_size_mm() * self.aspect_multiplier_raw as u32 * 3 / 256
    }
}

/// One DisplayID Type VI detailed timing entry (tag `0x13`).
///
/// Entries are 14 bytes, or 17 bytes when [`Self::size_info`] is present.
/// Stored fields are value-minus-1 on the wire (pixel clock in 1 kHz units),
/// like Type I/VII, but packed into 14/17 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayIdType6Timing {
    /// Pixel clock in kHz (22-bit stored value plus 1).
    pub pixel_clock_khz: u32,
    /// Active horizontal pixels (15-bit stored value plus 1).
    pub h_active: u32,
    /// Horizontal blanking pixels (12-bit stored value plus 1).
    pub h_blank: u32,
    /// Horizontal sync offset (front porch) in pixels (12-bit stored plus 1).
    pub h_sync_offset: u32,
    /// Horizontal sync width in pixels (8-bit stored value plus 1).
    pub h_sync_width: u32,
    /// Active vertical lines (15-bit stored value plus 1).
    pub v_active: u32,
    /// Vertical blanking lines (8-bit stored value plus 1).
    pub v_blank: u32,
    /// Vertical sync offset (front porch) in lines (8-bit stored plus 1).
    pub v_sync_offset: u32,
    /// Vertical sync width in lines (4-bit stored value plus 1).
    pub v_sync_width: u32,
    /// Horizontal sync polarity (bit 15 of the H-active word).
    pub h_sync_positive: bool,
    /// Vertical sync polarity (bit 15 of the V-active word).
    pub v_sync_positive: bool,
    /// Whether the timing is interlaced (byte 13 bit 7).
    pub interlaced: bool,
    /// Stereoscopic 3D mode (byte 13 bits 6:5).
    pub stereo_3d: DisplayIdStereo3d,
    /// Preferred timing (bit 23 of the pixel-clock field).
    pub preferred: bool,
    /// Optional aspect/size segment; present iff the entry is 17 bytes.
    pub size_info: Option<DisplayIdType6SizeInfo>,
}

/// DisplayID 1.x Product Serial Number (tag `0x0A`) or General Purpose ASCII
/// String (tag `0x0B`) payload.
///
/// The payload is stored verbatim because DisplayID strings are commonly
/// newline-terminated and space-padded, and malformed devices may emit
/// non-UTF-8 bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdStringBlock {
    /// Exact raw payload bytes.
    pub bytes: Vec<u8>,
}

impl DisplayIdStringBlock {
    /// Return the payload as a UTF-8 string, or `None` if it is not valid UTF-8.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        std::str::from_utf8(&self.bytes).ok()
    }

    /// Return a lossy UTF-8 view of the payload, replacing invalid sequences.
    #[must_use]
    pub fn lossy(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(&self.bytes)
    }
}

/// Stereoscopic 3D timing applicability of a DisplayID Stereo Display
/// Interface Data Block (revision bits 7..6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdStereoTimingScope {
    /// Timings that explicitly report 3D capability (code 0).
    Explicit3d,
    /// Timings that explicitly report 3D capability together with the timing
    /// codes listed in the block (code 1).
    Explicit3dWithListedCodes,
    /// All listed timings (code 2).
    AllListedTimings,
    /// Only the timing codes listed in the block (code 3).
    OnlyListedCodes,
}

impl DisplayIdStereoTimingScope {
    const fn from_bits(value: u8) -> Self {
        match value & 0x03 {
            0 => Self::Explicit3d,
            1 => Self::Explicit3dWithListedCodes,
            2 => Self::AllListedTimings,
            _ => Self::OnlyListedCodes,
        }
    }

    /// Return the two-bit revision encoding.
    #[must_use]
    pub const fn bits(self) -> u8 {
        match self {
            Self::Explicit3d => 0,
            Self::Explicit3dWithListedCodes => 1,
            Self::AllListedTimings => 2,
            Self::OnlyListedCodes => 3,
        }
    }

    /// Return whether the block carries timing-code descriptors after the
    /// stereo interface method block (revision bit 6).
    #[must_use]
    pub const fn has_timing_codes(self) -> bool {
        matches!(
            self,
            Self::Explicit3dWithListedCodes | Self::OnlyListedCodes
        )
    }
}

/// Mirroring mode of a DisplayID Dual Interface stereo method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdStereoMirroring {
    /// No mirroring (code 0).
    None,
    /// Left/right mirroring (code 1).
    LeftRight,
    /// Top/bottom mirroring (code 2).
    TopBottom,
    /// Reserved mirroring code (code 3).
    Reserved,
}

impl DisplayIdStereoMirroring {
    const fn from_code(code: u8) -> Self {
        match code & 0x03 {
            0 => Self::None,
            1 => Self::LeftRight,
            2 => Self::TopBottom,
            _ => Self::Reserved,
        }
    }

    const fn code(self) -> u8 {
        match self {
            Self::None => 0,
            Self::LeftRight => 1,
            Self::TopBottom => 2,
            Self::Reserved => 3,
        }
    }
}

/// Stereo interface method carried by a DisplayID Stereo Display Interface
/// Data Block (tag `0x10` or `0x27`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DisplayIdStereoMethod {
    /// Frame/field sequential stereo (method code 0).
    FieldSequential {
        /// Parameter bit 0: `true` selects 0/1 L/R polarity, `false` selects 1/0.
        lr_polarity_0_1: bool,
    },
    /// Side-by-side stereo (method code 1).
    SideBySide {
        /// Parameter bit 0: `true` when the left half carries the right-eye view.
        right_eye_in_left_half: bool,
    },
    /// Pixel-interleaved stereo (method code 2).
    PixelInterleaved {
        /// Eight-byte interleave mask; each byte describes one row.
        pattern: [u8; 8],
    },
    /// Dual-interface stereo (method code 3).
    DualInterface {
        /// Parameter bit 0: `true` when this interface carries the right-eye view.
        right_eye: bool,
        /// Mirroring mode (parameter bits 2..1).
        mirroring: DisplayIdStereoMirroring,
    },
    /// Multi-view stereo (method code 4).
    MultiView {
        /// Number of views (parameter byte 0).
        views: u8,
        /// Interleaving method code (parameter byte 1).
        interleaving_method: u8,
    },
    /// Stacked-frame stereo (method code 5).
    StackedFrame {
        /// Parameter bit 0: `true` when the top half carries the right-eye view.
        right_eye_in_top_half: bool,
    },
    /// Proprietary stereo method (method code `0xFF`) with raw parameters.
    Proprietary {
        /// Method-specific parameter bytes.
        parameters: Vec<u8>,
    },
    /// Reserved stereo method code with raw parameters.
    Reserved {
        /// Method code (`6..=0xFE`).
        code: u8,
        /// Method-specific parameter bytes.
        parameters: Vec<u8>,
    },
}

/// One timing-code descriptor group in a DisplayID Stereo Display Interface
/// Data Block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdStereoTimingCodeGroup {
    /// Timing-code type in bits 7..6: 0 = DMT, 1 = CTA VIC, 2 = HDMI VIC,
    /// 3 = reserved.
    pub code_type: u8,
    /// One-byte timing codes in source order (up to 31).
    pub codes: Vec<u8>,
}

/// Typed DisplayID Stereo Display Interface Data Block (tag `0x10` in
/// DisplayID 1.x, tag `0x27` in DisplayID 2.x).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdStereoInterface {
    /// Stereoscopic 3D timing applicability (revision bits 7..6).
    pub timing_scope: DisplayIdStereoTimingScope,
    /// Stereo interface method.
    pub method: DisplayIdStereoMethod,
    /// Timing-code descriptor groups in source order. Empty unless
    /// [`DisplayIdStereoTimingScope::has_timing_codes`] is true.
    pub timing_codes: Vec<DisplayIdStereoTimingCodeGroup>,
}

/// Typed DisplayID 1.x or 2.x Display Parameters Data Block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdDisplayParameters {
    /// Horizontal image size in millimetres.
    pub horizontal_image_size_mm: u16,
    /// Vertical image size in millimetres.
    pub vertical_image_size_mm: u16,
    /// Horizontal native pixel count.
    pub horizontal_pixel_count: u16,
    /// Vertical native pixel count.
    pub vertical_pixel_count: u16,
    /// Display feature flags.
    pub features: u8,
    /// Primary color 1 chromaticity bytes.
    pub primary_color_1: [u8; 3],
    /// Primary color 2 chromaticity bytes.
    pub primary_color_2: [u8; 3],
    /// Primary color 3 chromaticity bytes.
    pub primary_color_3: [u8; 3],
    /// White-point chromaticity bytes.
    pub white_point: [u8; 3],
    /// Maximum luminance for full-screen white.
    pub max_luminance_full: u16,
    /// Maximum luminance for a 10-percent window.
    pub max_luminance_10_percent: u16,
    /// Minimum luminance.
    pub min_luminance: u16,
    /// Color depth and display technology flags.
    pub color_depth_and_technology: u8,
    /// Gamma and EOTF byte.
    pub gamma_eotf: u8,
    /// Original payload bytes.
    pub raw: Vec<u8>,
}

/// Typed DisplayID 1.x Display Parameters Data Block (Tag 0x01).
///
/// The 1.x block uses a 12-byte payload that predates the 29-byte DisplayID
/// 2.0 Display Parameters layout (Tag 0x21).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdDisplayParameters1x {
    /// Horizontal image size in tenths of a millimetre.
    pub horizontal_image_size_tenth_mm: u16,
    /// Vertical image size in tenths of a millimetre.
    pub vertical_image_size_tenth_mm: u16,
    /// Horizontal native pixel count.
    pub horizontal_pixel_count: u16,
    /// Vertical native pixel count.
    pub vertical_pixel_count: u16,
    /// Display feature support flags (byte 8).
    pub features: u8,
    /// Gamma byte (byte 9): `(value + 100) / 100`; `0xFF` means unspecified.
    pub gamma: u8,
    /// Aspect ratio byte (byte 10): `(value + 100) / 100`.
    pub aspect_ratio: u8,
    /// Dynamic bpc byte (byte 11): low nibble native bpc minus 1, high nibble
    /// overall bpc minus 1.
    pub dynamic_bpc: u8,
    /// Original payload bytes.
    pub raw: Vec<u8>,
}

impl DisplayIdDisplayParameters1x {
    /// Gamma value, or `None` when the gamma byte is `0xFF` (unspecified).
    #[must_use]
    pub fn gamma_value(&self) -> Option<f32> {
        (self.gamma != 0xFF).then(|| (f32::from(self.gamma) + 100.0) / 100.0)
    }

    /// Aspect ratio value derived from the aspect ratio byte.
    #[must_use]
    pub fn aspect_ratio_value(&self) -> f32 {
        (f32::from(self.aspect_ratio) + 100.0) / 100.0
    }

    /// Native dynamic bit depth in bits per component.
    #[must_use]
    pub const fn native_bpc(&self) -> u8 {
        (self.dynamic_bpc & 0x0F) + 1
    }

    /// Overall dynamic bit depth in bits per component.
    #[must_use]
    pub const fn overall_bpc(&self) -> u8 {
        ((self.dynamic_bpc >> 4) & 0x0F) + 1
    }
}

/// A CIE chromaticity point from a DisplayID Color Characteristics Data Block.
///
/// Coordinates are 12-bit fractions with a denominator of 4096
/// (`x = value / 4096`, `y = value / 4096`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayIdColorPoint {
    /// CIE x coordinate (numerator over 4096).
    pub x: u16,
    /// CIE y coordinate (numerator over 4096).
    pub y: u16,
}

/// Standard color space identifier of a DisplayID Color Characteristics Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdColorSpace {
    /// sRGB (identifier 0).
    Srgb,
    /// ITU-R BT.601 (identifier 1).
    Bt601,
    /// ITU-R BT.709 (identifier 2).
    Bt709,
    /// Adobe RGB (identifier 3).
    AdobeRgb,
    /// DCI-P3 (identifier 4).
    DciP3,
    /// NTSC (identifier 5).
    Ntsc,
    /// EBU (identifier 6).
    Ebu,
    /// Adobe Wide Gamut RGB (identifier 7).
    AdobeWideGamutRgb,
    /// DICOM (identifier 8).
    Dicom,
    /// Reserved identifier (9 or above), preserved verbatim.
    Reserved(u8),
}

impl DisplayIdColorSpace {
    const fn from_byte(value: u8) -> Self {
        match value {
            0 => Self::Srgb,
            1 => Self::Bt601,
            2 => Self::Bt709,
            3 => Self::AdobeRgb,
            4 => Self::DciP3,
            5 => Self::Ntsc,
            6 => Self::Ebu,
            7 => Self::AdobeWideGamutRgb,
            8 => Self::Dicom,
            other => Self::Reserved(other),
        }
    }

    const fn to_byte(self) -> u8 {
        match self {
            Self::Srgb => 0,
            Self::Bt601 => 1,
            Self::Bt709 => 2,
            Self::AdobeRgb => 3,
            Self::DciP3 => 4,
            Self::Ntsc => 5,
            Self::Ebu => 6,
            Self::AdobeWideGamutRgb => 7,
            Self::Dicom => 8,
            Self::Reserved(value) => value,
        }
    }
}

/// Primary-color definition of a DisplayID Color Characteristics Data Block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DisplayIdColorPrimaries {
    /// Standard color space, used when the block carries no explicit primaries.
    ColorSpace(DisplayIdColorSpace),
    /// Explicit primary coordinates in source order (1..=7 entries).
    Coordinates(Vec<DisplayIdColorPoint>),
}

/// DisplayID Color Characteristics Data Block (Tag `0x02`).
///
/// The block revision byte carries the CIE coordinate system (bit 7), an
/// associated Transfer Characteristics Data Block identifier (bits 6..3), and
/// the revision number (bits 2..0, normally 1). Typed encoding emits revision
/// number 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdColorCharacteristics {
    /// Uses CIE 1976 coordinates when true, CIE 1931 when false (revision bit 7).
    pub cie_1976: bool,
    /// Associated Transfer Characteristics Data Block identifier, 0 = none (revision bits 6..3).
    pub transfer_characteristics_id: u8,
    /// Uses temporal color when true, spatial color when false (payload byte 0 bit 7).
    pub temporal_color: bool,
    /// Standard color space or explicit primaries (payload byte 0 bits 6..4).
    pub primaries: DisplayIdColorPrimaries,
    /// White points in source order (up to 15; payload byte 0 bits 3..0).
    pub white_points: Vec<DisplayIdColorPoint>,
    /// Original payload bytes.
    pub raw: Vec<u8>,
}

/// DisplayID Dynamic Video Timing Range Limits Data Block (Tag 0x25 in 2.0, Tag 0x09 in 1.x).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdDynamicVideoTimingRange {
    /// Minimum pixel clock in kHz (1 kHz .. 16,777,216 kHz).
    pub min_pixel_clock_khz: u32,
    /// Maximum pixel clock in kHz (1 kHz .. 16,777,216 kHz).
    pub max_pixel_clock_khz: u32,
    /// Minimum vertical refresh rate in Hz.
    pub min_vfreq_hz: u8,
    /// Maximum vertical refresh rate in Hz.
    pub max_vfreq_hz: u16,
    /// Seamless dynamic video timing change / VRR support flag.
    pub seamless_dynamic_video_timing: bool,
    /// Original payload bytes.
    pub raw: Vec<u8>,
}

/// DisplayID 1.x Video Timing Range Limits Data Block (Tag 0x09).
///
/// Distinct from the 2.0 [`DisplayIdDynamicVideoTimingRange`] (Tag 0x25):
/// the 1.x block is a fixed 15-byte structure that additionally carries
/// horizontal-frequency, horizontal-blanking and vertical-blanking limits,
/// plus CVT/interlaced/device-class capability flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdVideoTimingRangeLimits {
    /// Minimum pixel clock in kHz.
    pub min_pixel_clock_khz: u32,
    /// Maximum pixel clock in kHz.
    pub max_pixel_clock_khz: u32,
    /// Minimum horizontal frequency in kHz.
    pub min_hfreq_khz: u8,
    /// Maximum horizontal frequency in kHz.
    pub max_hfreq_khz: u8,
    /// Minimum horizontal blanking in pixels.
    pub min_h_blanking: u16,
    /// Minimum vertical refresh rate in Hz.
    pub min_vfreq_hz: u8,
    /// Maximum vertical refresh rate in Hz.
    pub max_vfreq_hz: u8,
    /// Minimum vertical blanking in lines.
    pub min_v_blanking: u16,
    /// Supports interlaced timings (flag bit 7).
    pub supports_interlaced: bool,
    /// Supports CVT timings (flag bit 6).
    pub supports_cvt: bool,
    /// Supports CVT reduced blanking (flag bit 5).
    pub supports_cvt_reduced_blanking: bool,
    /// Discrete-frequency display device (flag bit 4).
    pub discrete_frequency: bool,
    /// Original payload bytes.
    pub raw: Vec<u8>,
}

/// DisplayID 2.0 Display Interface Features Data Block (Tag 0x26).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdInterfaceFeatures {
    /// Color-depth support for RGB encoding (byte 0): bit0=6bpc, bit1=8bpc,
    /// bit2=10bpc, bit3=12bpc, bit4=14bpc, bit5=16bpc.
    pub color_depth_rgb: u8,
    /// Color-depth support for YCbCr 4:4:4 encoding (byte 1).
    pub color_depth_ycbcr444: u8,
    /// Color-depth support for YCbCr 4:2:2 encoding (byte 2).
    pub color_depth_ycbcr422: u8,
    /// Color-depth support for YCbCr 4:2:0 encoding (byte 3).
    pub color_depth_ycbcr420: u8,
    /// Minimum pixel rate for YCbCr 4:2:0 in 74.25 MP/s units, 0 = supported at all modes (byte 4).
    pub min_ycbcr420_pixel_rate: u8,
    /// Audio capability and feature support flags (byte 5).
    pub audio_flags: u8,
    /// Color space and EOTF combination 1 flags (byte 6).
    pub colorspace_eotf_1: u8,
    /// Color space and EOTF combination 2 flags, reserved (byte 7).
    pub colorspace_eotf_2: u8,
    /// Number of additional color space and EOTF bytes (byte 8).
    pub additional_colorspace_count: u8,
    /// Original payload bytes.
    pub raw: Vec<u8>,
}

const fn bpc_444_supported(flags: u8, bpc: u8) -> bool {
    matches!(bpc, 6 | 8 | 10 | 12 | 14 | 16) && (flags & (1 << ((bpc / 2) - 3))) != 0
}

const fn bpc_4xx_supported(flags: u8, bpc: u8) -> bool {
    matches!(bpc, 8 | 10 | 12 | 14 | 16) && (flags & (1 << ((bpc / 2) - 4))) != 0
}

impl DisplayIdInterfaceFeatures {
    /// Return whether the given RGB bit depth (6, 8, 10, 12, 14, or 16 bpc) is supported.
    #[must_use]
    pub const fn supports_rgb_bpc(&self, bpc: u8) -> bool {
        Self::supports_rgb_bpc_flags(self.color_depth_rgb, bpc)
    }

    /// Return whether the given YCbCr 4:4:4 bit depth is supported.
    #[must_use]
    pub const fn supports_ycbcr444_bpc(&self, bpc: u8) -> bool {
        Self::supports_ycbcr_bpc_flags(self.color_depth_ycbcr444, bpc)
    }

    /// Return whether the given YCbCr 4:2:2 bit depth is supported.
    #[must_use]
    pub const fn supports_ycbcr422_bpc(&self, bpc: u8) -> bool {
        Self::supports_ycbcr_bpc_flags(self.color_depth_ycbcr422, bpc)
    }

    /// Return whether the given YCbCr 4:2:0 bit depth is supported.
    #[must_use]
    pub const fn supports_ycbcr420_bpc(&self, bpc: u8) -> bool {
        Self::supports_ycbcr_bpc_flags(self.color_depth_ycbcr420, bpc)
    }

    /// RGB encoding bit-depth bit positions: bit0=6bpc, bit1=8bpc, ..., bit5=16bpc.
    const fn supports_rgb_bpc_flags(flags: u8, bpc: u8) -> bool {
        bpc_444_supported(flags, bpc)
    }

    /// YCbCr (4:4:4 / 4:2:2 / 4:2:0) bit-depth bit positions: bit0=8bpc, bit1=10bpc, ..., bit4=16bpc.
    const fn supports_ycbcr_bpc_flags(flags: u8, bpc: u8) -> bool {
        bpc_4xx_supported(flags, bpc)
    }

    /// Return whether BT.2020 color space with SMPTE ST 2084 (PQ) EOTF is supported.
    #[must_use]
    pub const fn supports_bt2020_st2084(&self) -> bool {
        self.colorspace_eotf_1 & (1 << 6) != 0
    }

    /// Return whether BT.2020 color space with the BT.2020 EOTF is supported.
    #[must_use]
    pub const fn supports_bt2020(&self) -> bool {
        self.colorspace_eotf_1 & (1 << 5) != 0
    }

    /// Return whether BT.709 color space with BT.1886 EOTF is supported.
    #[must_use]
    pub const fn supports_bt709(&self) -> bool {
        self.colorspace_eotf_1 & (1 << 2) != 0
    }
}

/// DisplayID Product Identification Data Block (Tag 0x20 in 2.0, Tag 0x00 in 1.x).
///
/// 2.0 uses an IEEE OUI for the vendor; 1.x uses a three-character vendor ID.
/// The 3-byte `vendor_id` is stored verbatim and `vendor_id_is_oui` distinguishes
/// the two layouts so a typed round-trip never mixes the field rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdProductIdentification {
    /// Vendor identifier: 2.0 IEEE OUI bytes or 1.x three-character vendor ID.
    pub vendor_id: [u8; 3],
    /// Whether `vendor_id` is a 2.0 IEEE OUI (true) or a 1.x character ID (false).
    pub vendor_id_is_oui: bool,
    /// Product code (2 bytes, LSB/MSB).
    pub product_code: u16,
    /// Serial number (4 bytes, little-endian), 0 if unspecified.
    pub serial_number: u32,
    /// Week of manufacture, 0 = unspecified, 255 = model-year tag.
    pub week_of_manufacture: u8,
    /// Year of manufacture / model year (2000 + stored value).
    pub year: u16,
    /// Product name raw bytes (exact, possibly non-UTF-8), up to 236 bytes.
    pub product_name: Vec<u8>,
    /// Original payload bytes.
    pub raw: Vec<u8>,
}

impl DisplayIdProductIdentification {
    /// Return the product name as a UTF-8 slice, or `None` if it is not valid UTF-8.
    #[must_use]
    pub fn product_name_str(&self) -> Option<&str> {
        std::str::from_utf8(&self.product_name).ok()
    }

    /// Return a lossy UTF-8 view of the product name, replacing invalid sequences.
    #[must_use]
    pub fn product_name_lossy(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(&self.product_name)
    }

    /// Whether byte 12 uses the model-year tag (`0xFF`) instead of a manufacture week.
    #[must_use]
    pub const fn is_model_year(&self) -> bool {
        self.week_of_manufacture == 0xFF
    }
}

/// DisplayID Tiled Display Topology Data Block (Tag 0x28 in 2.0, Tag 0x12 in 1.x).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdTiledDisplayTopology {
    /// Raw capability flags byte.
    pub caps: u8,
    /// Horizontal tile count (1..=64).
    pub tiles_h: u8,
    /// Vertical tile count (1..=64).
    pub tiles_v: u8,
    /// Horizontal tile location (0-based).
    pub tile_location_h: u8,
    /// Vertical tile location (0-based).
    pub tile_location_v: u8,
    /// Tile width in pixels (1..=65536).
    pub tile_width: u16,
    /// Tile height in pixels (1..=65536).
    pub tile_height: u16,
    /// Pixel multiplier for bevel sizes (0 = no bevel scale).
    pub pixel_multiplier: u8,
    /// Top bevel size, present when bevel info is available.
    pub bevel_top: Option<u8>,
    /// Bottom bevel size, present when bevel info is available.
    pub bevel_bottom: Option<u8>,
    /// Right bevel size, present when bevel info is available.
    pub bevel_right: Option<u8>,
    /// Left bevel size, present when bevel info is available.
    pub bevel_left: Option<u8>,
    /// Vendor identifier: 2.0 IEEE OUI or 1.x character ID.
    pub vendor_id: [u8; 3],
    /// Whether `vendor_id` is a 2.0 IEEE OUI (true) or a 1.x character ID (false).
    pub vendor_id_is_oui: bool,
    /// Tiled display product code.
    pub product_code: u16,
    /// Tiled display serial number.
    pub serial_number: u32,
    /// Original payload bytes.
    pub raw: Vec<u8>,
}

impl DisplayIdTiledDisplayTopology {
    /// Whether bevel information is present (capability bit 6).
    #[must_use]
    pub const fn has_bevel_info(&self) -> bool {
        self.caps & 0x40 != 0
    }

    /// Whether the tiled display is a single physical enclosure (capability bit 7).
    #[must_use]
    pub const fn single_enclosure(&self) -> bool {
        self.caps & 0x80 != 0
    }

    /// Behavior when this is the only visible tile (capability bits 0..2).
    #[must_use]
    pub const fn only_tile_behavior(&self) -> u8 {
        self.caps & 0x07
    }

    /// Behavior when more than one tile is visible but not all (capability bits 3..4).
    #[must_use]
    pub const fn multi_tile_behavior(&self) -> u8 {
        (self.caps >> 3) & 0x03
    }
}

/// DisplayID Type IX formula-based timing descriptor (part of tag 0x24).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayIdFormulaTiming {
    /// Horizontal active pixels (1..=65536).
    pub h_active: u16,
    /// Vertical active lines (1..=65536).
    pub v_active: u16,
    /// Vertical refresh rate in Hz (1..=256).
    pub v_refresh_hz: u16,
    /// Timing formula: 0 = CVT, 1 = CVT-RB, 2 = CVT-R2.
    pub formula: u8,
    /// Whether the NTSC refresh rate × (1000/1001) variant is supported.
    pub ntsc_refresh: bool,
    /// Stereoscopic 3D mode (bits 6..5): 0 = mono, 1 = 3D, 2 = user action.
    pub stereo_3d: u8,
}

/// One DisplayID Type X formula-based timing entry (tag `0x2A`).
///
/// Entries are 6, 7, or 8 bytes; the block revision selects a common size for
/// all entries. The optional bytes carry a 10-bit refresh rate and the CVT-RB3
/// blanking adjustments. Formula values use the same numbering as
/// [`DisplayIdFormulaTiming::formula`]: 1 = CVT-RB, 2 = CVT-RB2, 3 = CVT-RB3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayIdTypeXTiming {
    /// Active horizontal pixels (16-bit stored value plus 1).
    pub h_active: u32,
    /// Active vertical lines (16-bit stored value plus 1).
    pub v_active: u32,
    /// Vertical refresh rate in Hz (up to 1024; wire stores rate - 1).
    pub v_refresh_hz: u16,
    /// Raw timing formula bits (byte 0 bits 2:0); 1..=3 are defined.
    pub formula: u8,
    /// `VR_HB` (byte 0 bit 4): 1000/1001 refresh for RB2, 160-pixel base
    /// horizontal blanking for RB3.
    pub vr_hb: bool,
    /// Early vertical sync required (byte 0 bit 3; RB3 only).
    pub early_vsync: bool,
    /// YCbCr 4:2:0 support (byte 0 bit 7).
    pub ycbcr420: bool,
    /// Stereoscopic 3D mode (byte 0 bits 6:5).
    pub stereo_3d: DisplayIdStereo3d,
    /// Delta horizontal blanking units (byte 6 bits 4:2; RB3).
    pub delta_h_blank: u8,
    /// Additional vertical blanking units (byte 6 bits 7:5; RB3).
    pub additional_v_blank: u8,
    /// Use the 300 µs alternate minimum vertical blanking time (byte 7 bit 0).
    pub alt_min_v_blank: bool,
}

impl DisplayIdTypeXTiming {
    /// Whether the descriptor selects CVT-RB2's 1000/1001 video refresh rate.
    #[must_use]
    pub const fn ntsc_refresh(&self) -> bool {
        self.formula == 2 && self.vr_hb
    }

    /// Horizontal blanking in pixels for CVT-RB3, including `VR_HB` and the
    /// delta adjustment. Returns `None` for other formulas.
    #[must_use]
    pub fn rb3_h_blank(&self) -> Option<u16> {
        if self.formula != 3 {
            return None;
        }
        let base: u16 = if self.vr_hb { 160 } else { 80 };
        let delta = u16::from(self.delta_h_blank);
        let h_blank = if self.vr_hb && delta > 5 {
            base.saturating_sub((delta - 5) * 8)
        } else {
            base + delta * 8
        };
        Some(h_blank.clamp(80, 200))
    }

    /// Minimum vertical blanking time in microseconds for CVT-RB3, including
    /// the alternate base and additional blanking units. Returns `None` for
    /// other formulas.
    #[must_use]
    pub fn rb3_min_v_blank_us(&self) -> Option<u16> {
        if self.formula != 3 {
            return None;
        }
        let base = if self.alt_min_v_blank { 300 } else { 460 };
        let unit = if self.alt_min_v_blank { 20 } else { 35 };
        Some(base + unit * u16::from(self.additional_v_blank))
    }

    /// Expand to a full detailed timing via the matching CVT formula.
    ///
    /// Returns `None` for reserved formulas, for flag combinations that the
    /// CVT formulas do not define, and for refresh rates above 1000 Hz (the
    /// [`crate::timing::compute_cvt`] cap).
    #[must_use]
    pub fn to_detailed_timing(&self) -> Option<crate::timing::DetailedTiming> {
        let freq = f64::from(self.v_refresh_hz);
        match self.formula {
            1 => {
                if self.vr_hb
                    || self.early_vsync
                    || self.delta_h_blank != 0
                    || self.additional_v_blank != 0
                {
                    return None;
                }
                crate::timing::compute_cvt(
                    self.h_active,
                    self.v_active,
                    freq,
                    crate::timing::TimingFormula::CVTRB,
                )
            }
            2 => {
                if self.early_vsync || self.delta_h_blank != 0 || self.additional_v_blank != 0 {
                    return None;
                }
                let multiplier = if self.vr_hb { 1000.0 / 1001.0 } else { 1.0 };
                crate::timing::compute_cvt_scaled(
                    self.h_active,
                    self.v_active,
                    freq,
                    crate::timing::TimingFormula::CVTRB2,
                    multiplier,
                )
            }
            3 => crate::timing::compute_cvt_rb3(
                self.h_active,
                self.v_active,
                freq,
                crate::timing::CvtRb3Options {
                    h_blank: self.rb3_h_blank()?,
                    min_v_blank_us: self.rb3_min_v_blank_us()?,
                    early_vsync: self.early_vsync,
                },
            ),
            _ => None,
        }
    }
}

/// DisplayID ContainerID Data Block (tag `0x29`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayIdContainerId {
    /// 16-byte container identifier.
    pub id: [u8; 16],
}

/// DisplayID VESA DMT Standard Timing presence bitmap (tag `0x07`).
///
/// The first ten payload bytes form a bitmap: bit `i`, counted from the least
/// significant bit of each byte, marks DMT ID `i + 1` as supported. This
/// covers DMT IDs `0x01`–`0x50`. DMT IDs are reported verbatim and are not
/// expanded to timings; payload bytes beyond the ten-byte bitmap are preserved
/// in [`Self::raw_tail`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdVesaDmtTimings {
    /// Presence bitmap bytes (at most ten).
    pub bitmap: Vec<u8>,
    /// Payload bytes beyond the ten-byte bitmap, preserved verbatim.
    pub raw_tail: Vec<u8>,
}

fn bitmap_ids(bitmap: &[u8], maximum_bytes: usize) -> Vec<u8> {
    let mut ids = Vec::new();
    for (byte_index, &byte) in bitmap.iter().take(maximum_bytes).enumerate() {
        let mut bits = byte;
        while bits != 0 {
            let bit = bits.trailing_zeros() as usize;
            ids.push((byte_index * 8 + bit + 1) as u8);
            bits &= bits - 1;
        }
    }
    ids
}

fn bitmap_contains(bitmap: &[u8], id: u8, maximum_id: u8) -> bool {
    if id == 0 || id > maximum_id {
        return false;
    }
    let bit = usize::from(id - 1);
    bitmap
        .get(bit / 8)
        .is_some_and(|byte| byte & (1 << (bit % 8)) != 0)
}

fn bitmap_set(bitmap: &mut [u8], id: u8) {
    let bit = usize::from(id - 1);
    bitmap[bit / 8] |= 1 << (bit % 8);
}

impl DisplayIdVesaDmtTimings {
    /// Build a canonical ten-byte bitmap from DMT IDs.
    ///
    /// IDs outside `0x01..=0x50` cannot be represented by the block.
    pub fn from_ids(ids: &[u8]) -> Result<Self, ExtensionWriteError> {
        let mut bitmap = vec![0u8; 10];
        for &id in ids {
            if !(1..=0x50).contains(&id) {
                return Err(ExtensionWriteError::InvalidDisplayIdDmtId { id });
            }
            bitmap_set(&mut bitmap, id);
        }
        Ok(Self {
            bitmap,
            raw_tail: Vec::new(),
        })
    }

    /// Return the supported DMT IDs in ascending order.
    #[must_use]
    pub fn ids(&self) -> Vec<u8> {
        bitmap_ids(&self.bitmap, 10)
    }

    /// Return whether the bitmap marks `dmt_id` as supported.
    #[must_use]
    pub fn supports(&self, dmt_id: u8) -> bool {
        bitmap_contains(&self.bitmap, dmt_id, 0x50)
    }
}

/// DisplayID CTA-861 VIC presence bitmap (tag `0x08`).
///
/// The first eight payload bytes form a bitmap: bit `i`, counted from the least
/// significant bit of each byte, marks CTA VIC `i + 1` as supported. This
/// covers VICs 1–64; payload bytes beyond the eight-byte bitmap are preserved
/// in [`Self::raw_tail`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdCtaVicTimings {
    /// Presence bitmap bytes (at most eight).
    pub bitmap: Vec<u8>,
    /// Payload bytes beyond the eight-byte bitmap, preserved verbatim.
    pub raw_tail: Vec<u8>,
}

impl DisplayIdCtaVicTimings {
    /// Build a canonical eight-byte bitmap from CTA VIC codes.
    ///
    /// VICs outside `1..=64` cannot be represented by the block.
    pub fn from_vics(vics: &[u8]) -> Result<Self, ExtensionWriteError> {
        let mut bitmap = vec![0u8; 8];
        for &vic in vics {
            if !(1..=64).contains(&vic) {
                return Err(ExtensionWriteError::InvalidDisplayIdVicCode { vic });
            }
            bitmap_set(&mut bitmap, vic);
        }
        Ok(Self {
            bitmap,
            raw_tail: Vec::new(),
        })
    }

    /// Return the supported CTA VIC codes in ascending order.
    #[must_use]
    pub fn vics(&self) -> Vec<u8> {
        bitmap_ids(&self.bitmap, 8)
    }

    /// Return whether the bitmap marks `vic` as supported.
    #[must_use]
    pub fn supports(&self, vic: u8) -> bool {
        bitmap_contains(&self.bitmap, vic, 64)
    }
}

/// DisplayID vendor-specific data block (Tag `0x7E` in 2.0, Tag `0x7F` in 1.x).
///
/// The payload starts with a three-byte IEEE OUI in wire order, followed by
/// vendor-defined bytes. Vendor semantics are not inferred; every byte after
/// the OUI is preserved verbatim in [`Self::payload`]. OUI bytes are kept
/// exactly as stored; some 1.x implementations write the Apple OUI in
/// reverse order (`FA-10-00`), and this type does not rewrite them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdVendorSpecific {
    /// Data-block revision byte exactly as stored.
    pub revision: u8,
    /// IEEE OUI bytes exactly as stored in the block.
    pub oui: [u8; 3],
    /// Vendor-defined payload bytes after the OUI.
    pub payload: Vec<u8>,
}

/// Display technology code of a DisplayID Display Device Data Block (tag `0x0C`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdDeviceTechnology {
    /// Monochrome CRT.
    MonochromeCrt,
    /// Standard tricolor CRT.
    StandardTricolorCrt,
    /// Other or undefined CRT.
    OtherCrt,
    /// Passive-matrix TN.
    PassiveMatrixTn,
    /// Passive-matrix cholesteric LC.
    PassiveMatrixCholestericLc,
    /// Passive-matrix ferroelectric LC.
    PassiveMatrixFerroelectricLc,
    /// Other passive-matrix LC type.
    OtherPassiveMatrixLc,
    /// Active-matrix TN.
    ActiveMatrixTn,
    /// Active-matrix IPS (all types).
    ActiveMatrixIps,
    /// Active-matrix VA (all types).
    ActiveMatrixVa,
    /// Active-matrix OCB.
    ActiveMatrixOcb,
    /// Active-matrix ferroelectric.
    ActiveMatrixFerroelectric,
    /// Other liquid-crystal type.
    OtherLiquidCrystal,
    /// DC plasma.
    DcPlasma,
    /// AC plasma.
    AcPlasma,
    /// Electroluminescent, except OEL/OLED.
    Electroluminescent,
    /// Inorganic LED.
    InorganicLed,
    /// Organic LED / OEL.
    OrganicLed,
    /// FED or similar cold-cathode phosphor-based type.
    FieldEmission,
    /// Electrophoretic.
    Electrophoretic,
    /// Electrochromic.
    Electrochromic,
    /// Electromechanical.
    Electromechanical,
    /// Electrowetting.
    Electrowetting,
    /// Other type not defined by the specification.
    Other,
    /// Reserved code, preserved verbatim.
    Reserved(u8),
}

impl DisplayIdDeviceTechnology {
    const fn from_byte(value: u8) -> Self {
        match value {
            0x00 => Self::MonochromeCrt,
            0x01 => Self::StandardTricolorCrt,
            0x02 => Self::OtherCrt,
            0x10 => Self::PassiveMatrixTn,
            0x11 => Self::PassiveMatrixCholestericLc,
            0x12 => Self::PassiveMatrixFerroelectricLc,
            0x13 => Self::OtherPassiveMatrixLc,
            0x14 => Self::ActiveMatrixTn,
            0x15 => Self::ActiveMatrixIps,
            0x16 => Self::ActiveMatrixVa,
            0x17 => Self::ActiveMatrixOcb,
            0x18 => Self::ActiveMatrixFerroelectric,
            0x1F => Self::OtherLiquidCrystal,
            0x20 => Self::DcPlasma,
            0x21 => Self::AcPlasma,
            0x30..=0x3F => Self::Electroluminescent,
            0x40..=0x4F => Self::InorganicLed,
            0x50..=0x5F => Self::OrganicLed,
            0x60..=0x6F => Self::FieldEmission,
            0x70..=0x7F => Self::Electrophoretic,
            0x80..=0x8F => Self::Electrochromic,
            0x90..=0x9F => Self::Electromechanical,
            0xA0..=0xAF => Self::Electrowetting,
            0xF0..=0xFF => Self::Other,
            other => Self::Reserved(other),
        }
    }

    const fn to_byte(self) -> u8 {
        match self {
            Self::MonochromeCrt => 0x00,
            Self::StandardTricolorCrt => 0x01,
            Self::OtherCrt => 0x02,
            Self::PassiveMatrixTn => 0x10,
            Self::PassiveMatrixCholestericLc => 0x11,
            Self::PassiveMatrixFerroelectricLc => 0x12,
            Self::OtherPassiveMatrixLc => 0x13,
            Self::ActiveMatrixTn => 0x14,
            Self::ActiveMatrixIps => 0x15,
            Self::ActiveMatrixVa => 0x16,
            Self::ActiveMatrixOcb => 0x17,
            Self::ActiveMatrixFerroelectric => 0x18,
            Self::OtherLiquidCrystal => 0x1F,
            Self::DcPlasma => 0x20,
            Self::AcPlasma => 0x21,
            Self::Electroluminescent => 0x30,
            Self::InorganicLed => 0x40,
            Self::OrganicLed => 0x50,
            Self::FieldEmission => 0x60,
            Self::Electrophoretic => 0x70,
            Self::Electrochromic => 0x80,
            Self::Electromechanical => 0x90,
            Self::Electrowetting => 0xA0,
            Self::Other => 0xF0,
            Self::Reserved(value) => value,
        }
    }
}

/// Display operating mode of a DisplayID Display Device Data Block (byte 1 bits 7:4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdOperatingMode {
    /// Direct-view reflective, ambient light.
    DirectViewReflectiveAmbient,
    /// Direct-view reflective, ambient light, also has a light source.
    DirectViewReflectiveAmbientWithLight,
    /// Direct-view reflective, uses a light source.
    DirectViewReflectiveLight,
    /// Direct-view transmissive, ambient light.
    DirectViewTransmissiveAmbient,
    /// Direct-view transmissive, ambient light, also has a light source.
    DirectViewTransmissiveAmbientWithLight,
    /// Direct-view transmissive, uses a light source.
    DirectViewTransmissiveLight,
    /// Direct-view emissive.
    DirectViewEmissive,
    /// Direct-view transflective, backlight off by default.
    DirectViewTransflectiveBacklightOff,
    /// Direct-view transflective, backlight on by default.
    DirectViewTransflectiveBacklightOn,
    /// Transparent display, ambient light.
    TransparentAmbient,
    /// Transparent emissive display.
    TransparentEmissive,
    /// Projection device using a reflective light modulator.
    ProjectionReflective,
    /// Projection device using a transmissive light modulator.
    ProjectionTransmissive,
    /// Projection device using an emissive image transducer.
    ProjectionEmissive,
    /// Reserved code, preserved verbatim.
    Reserved(u8),
}

impl DisplayIdOperatingMode {
    const fn from_nibble(value: u8) -> Self {
        match value & 0x0F {
            0x0 => Self::DirectViewReflectiveAmbient,
            0x1 => Self::DirectViewReflectiveAmbientWithLight,
            0x2 => Self::DirectViewReflectiveLight,
            0x3 => Self::DirectViewTransmissiveAmbient,
            0x4 => Self::DirectViewTransmissiveAmbientWithLight,
            0x5 => Self::DirectViewTransmissiveLight,
            0x6 => Self::DirectViewEmissive,
            0x7 => Self::DirectViewTransflectiveBacklightOff,
            0x8 => Self::DirectViewTransflectiveBacklightOn,
            0x9 => Self::TransparentAmbient,
            0xA => Self::TransparentEmissive,
            0xB => Self::ProjectionReflective,
            0xC => Self::ProjectionTransmissive,
            0xD => Self::ProjectionEmissive,
            other => Self::Reserved(other),
        }
    }

    const fn to_nibble(self) -> u8 {
        match self {
            Self::DirectViewReflectiveAmbient => 0x0,
            Self::DirectViewReflectiveAmbientWithLight => 0x1,
            Self::DirectViewReflectiveLight => 0x2,
            Self::DirectViewTransmissiveAmbient => 0x3,
            Self::DirectViewTransmissiveAmbientWithLight => 0x4,
            Self::DirectViewTransmissiveLight => 0x5,
            Self::DirectViewEmissive => 0x6,
            Self::DirectViewTransflectiveBacklightOff => 0x7,
            Self::DirectViewTransflectiveBacklightOn => 0x8,
            Self::TransparentAmbient => 0x9,
            Self::TransparentEmissive => 0xA,
            Self::ProjectionReflective => 0xB,
            Self::ProjectionTransmissive => 0xC,
            Self::ProjectionEmissive => 0xD,
            Self::Reserved(value) => value & 0x0F,
        }
    }
}

/// Default orientation of a DisplayID Display Device Data Block (byte 7 bits 7:6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdDefaultOrientation {
    /// Landscape.
    Landscape,
    /// Portrait.
    Portrait,
    /// Not fixed.
    NotFixed,
    /// Undefined.
    Undefined,
}

impl DisplayIdDefaultOrientation {
    const fn from_bits(value: u8) -> Self {
        match value & 0x03 {
            0 => Self::Landscape,
            1 => Self::Portrait,
            2 => Self::NotFixed,
            _ => Self::Undefined,
        }
    }

    const fn bits(self) -> u8 {
        match self {
            Self::Landscape => 0,
            Self::Portrait => 1,
            Self::NotFixed => 2,
            Self::Undefined => 3,
        }
    }
}

/// Rotation capability of a DisplayID Display Device Data Block (byte 7 bits 5:4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdRotationCapability {
    /// Rotation is not supported.
    None,
    /// Can rotate 90 degrees clockwise.
    Clockwise90,
    /// Can rotate 90 degrees counterclockwise.
    CounterClockwise90,
    /// Can rotate 90 degrees in either direction.
    EitherDirection,
}

impl DisplayIdRotationCapability {
    const fn from_bits(value: u8) -> Self {
        match value & 0x03 {
            0 => Self::None,
            1 => Self::Clockwise90,
            2 => Self::CounterClockwise90,
            _ => Self::EitherDirection,
        }
    }

    const fn bits(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Clockwise90 => 1,
            Self::CounterClockwise90 => 2,
            Self::EitherDirection => 3,
        }
    }
}

/// Zero-pixel location of a DisplayID Display Device Data Block (byte 7 bits 3:2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdZeroPixelLocation {
    /// Upper left.
    UpperLeft,
    /// Upper right.
    UpperRight,
    /// Lower left.
    LowerLeft,
    /// Lower right.
    LowerRight,
}

impl DisplayIdZeroPixelLocation {
    const fn from_bits(value: u8) -> Self {
        match value & 0x03 {
            0 => Self::UpperLeft,
            1 => Self::UpperRight,
            2 => Self::LowerLeft,
            _ => Self::LowerRight,
        }
    }

    const fn bits(self) -> u8 {
        match self {
            Self::UpperLeft => 0,
            Self::UpperRight => 1,
            Self::LowerLeft => 2,
            Self::LowerRight => 3,
        }
    }
}

/// Scan direction of a DisplayID Display Device Data Block (byte 7 bits 1:0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdScanDirection {
    /// Not defined.
    NotDefined,
    /// Fast scan on the major (long) axis, slow scan on the minor axis.
    MajorAxisFast,
    /// Fast scan on the minor (short) axis, slow scan on the major axis.
    MinorAxisFast,
    /// Reserved value `0x03`.
    Reserved,
}

impl DisplayIdScanDirection {
    const fn from_bits(value: u8) -> Self {
        match value & 0x03 {
            0 => Self::NotDefined,
            1 => Self::MajorAxisFast,
            2 => Self::MinorAxisFast,
            _ => Self::Reserved,
        }
    }

    const fn bits(self) -> u8 {
        match self {
            Self::NotDefined => 0,
            Self::MajorAxisFast => 1,
            Self::MinorAxisFast => 2,
            Self::Reserved => 3,
        }
    }
}

/// Sub-pixel layout of a DisplayID Display Device Data Block (byte 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdSubpixelLayout {
    /// Not defined.
    NotDefined,
    /// RGB vertical stripes.
    RgbVerticalStripes,
    /// RGB horizontal stripes.
    RgbHorizontalStripes,
    /// Vertical stripes using primary order.
    PrimaryOrderVerticalStripes,
    /// Horizontal stripes using primary order.
    PrimaryOrderHorizontalStripes,
    /// Quad sub-pixels, red at top left.
    QuadRedTopLeft,
    /// Quad sub-pixels, red at bottom left.
    QuadRedBottomLeft,
    /// Delta (triad) RGB sub-pixels.
    DeltaTriad,
    /// Mosaic.
    Mosaic,
    /// Quad sub-pixels, RGB plus one additional color.
    QuadPlusOneColor,
    /// Five sub-pixels, RGB plus two additional colors.
    FiveSubpixels,
    /// Six sub-pixels, RGB plus three additional colors.
    SixSubpixels,
    /// Clairvoyante PenTile Matrix layout.
    PenTile,
    /// Reserved code, preserved verbatim.
    Reserved(u8),
}

impl DisplayIdSubpixelLayout {
    const fn from_byte(value: u8) -> Self {
        match value {
            0x00 => Self::NotDefined,
            0x01 => Self::RgbVerticalStripes,
            0x02 => Self::RgbHorizontalStripes,
            0x03 => Self::PrimaryOrderVerticalStripes,
            0x04 => Self::PrimaryOrderHorizontalStripes,
            0x05 => Self::QuadRedTopLeft,
            0x06 => Self::QuadRedBottomLeft,
            0x07 => Self::DeltaTriad,
            0x08 => Self::Mosaic,
            0x09 => Self::QuadPlusOneColor,
            0x0A => Self::FiveSubpixels,
            0x0B => Self::SixSubpixels,
            0x0C => Self::PenTile,
            other => Self::Reserved(other),
        }
    }

    const fn to_byte(self) -> u8 {
        match self {
            Self::NotDefined => 0x00,
            Self::RgbVerticalStripes => 0x01,
            Self::RgbHorizontalStripes => 0x02,
            Self::PrimaryOrderVerticalStripes => 0x03,
            Self::PrimaryOrderHorizontalStripes => 0x04,
            Self::QuadRedTopLeft => 0x05,
            Self::QuadRedBottomLeft => 0x06,
            Self::DeltaTriad => 0x07,
            Self::Mosaic => 0x08,
            Self::QuadPlusOneColor => 0x09,
            Self::FiveSubpixels => 0x0A,
            Self::SixSubpixels => 0x0B,
            Self::PenTile => 0x0C,
            Self::Reserved(value) => value,
        }
    }
}

/// DisplayID Display Device Data Block (Tag `0x0C`, 13 payload bytes).
///
/// Native pixel counts use `0` for "not defined"; nonzero values are stored as
/// one less than the actual count on the wire and are decoded to the actual
/// pixel count here. Dot/pixel pitch is stored in hundredths of a millimetre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdDisplayDeviceData {
    /// Display technology (byte 0).
    pub technology: DisplayIdDeviceTechnology,
    /// Operating mode (byte 1 bits 7:4).
    pub operating_mode: DisplayIdOperatingMode,
    /// Backlight may be switched on and off (byte 1 bit 3).
    pub backlight_switchable: bool,
    /// Backlight intensity can be controlled (byte 1 bit 2).
    pub backlight_controllable: bool,
    /// Native horizontal pixels (`0` = not defined, otherwise 1..=65536).
    pub native_horizontal_pixels: u32,
    /// Native vertical pixels (`0` = not defined, otherwise 1..=65536).
    pub native_vertical_pixels: u32,
    /// Aspect ratio times 100 (byte 5 plus 100; 100 = 1.00).
    pub aspect_ratio_x100: u16,
    /// Default orientation (byte 7 bits 7:6).
    pub default_orientation: DisplayIdDefaultOrientation,
    /// Rotation capability (byte 7 bits 5:4).
    pub rotation_capability: DisplayIdRotationCapability,
    /// Zero-pixel location (byte 7 bits 3:2).
    pub zero_pixel_location: DisplayIdZeroPixelLocation,
    /// Scan direction (byte 7 bits 1:0).
    pub scan_direction: DisplayIdScanDirection,
    /// Sub-pixel layout (byte 8).
    pub subpixel_layout: DisplayIdSubpixelLayout,
    /// Horizontal dot/pixel pitch in hundredths of a millimetre (byte 9).
    pub horizontal_pitch_hundredths_mm: u8,
    /// Vertical dot/pixel pitch in hundredths of a millimetre (byte 10).
    pub vertical_pitch_hundredths_mm: u8,
    /// Color bit depth (byte 11 low nibble; `0` = not defined).
    pub color_bit_depth: u8,
    /// Response time in milliseconds (byte 12 bits 6:0).
    pub response_time_ms: u8,
    /// Whether the response time is measured white-to-black (byte 12 bit 7).
    pub response_time_white_to_black: bool,
}

/// DisplayID Interface Power Sequencing Data Block (Tag `0x0D`, 6 payload bytes).
///
/// T1 stores a minimum in 0.1 ms units and a maximum in 2 ms units. T2/T3
/// store maxima in 2 ms units; T4/T5/T6 store minima in 10 ms units. Reserved
/// bits in the payload are not represented and encode as zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdInterfacePowerSequencing {
    /// T1 minimum in 0.1 ms units (0..=15).
    pub t1_min_tenths_ms: u8,
    /// T1 maximum in 2 ms units (0..=15).
    pub t1_max_units_2ms: u8,
    /// T2 maximum in 2 ms units (0..=63).
    pub t2_max_units_2ms: u8,
    /// T3 maximum in 2 ms units (0..=63).
    pub t3_max_units_2ms: u8,
    /// T4 minimum in 10 ms units (0..=127).
    pub t4_min_units_10ms: u8,
    /// T5 minimum in 10 ms units (0..=63).
    pub t5_min_units_10ms: u8,
    /// T6 minimum in 10 ms units (0..=63).
    pub t6_min_units_10ms: u8,
}

impl DisplayIdInterfacePowerSequencing {
    /// T1 minimum in microseconds.
    #[must_use]
    pub const fn t1_min_us(&self) -> u32 {
        self.t1_min_tenths_ms as u32 * 100
    }

    /// T1 maximum in microseconds.
    #[must_use]
    pub const fn t1_max_us(&self) -> u32 {
        self.t1_max_units_2ms as u32 * 2_000
    }

    /// T2 maximum in microseconds.
    #[must_use]
    pub const fn t2_max_us(&self) -> u32 {
        self.t2_max_units_2ms as u32 * 2_000
    }

    /// T3 maximum in microseconds.
    #[must_use]
    pub const fn t3_max_us(&self) -> u32 {
        self.t3_max_units_2ms as u32 * 2_000
    }

    /// T4 minimum in microseconds.
    #[must_use]
    pub const fn t4_min_us(&self) -> u32 {
        self.t4_min_units_10ms as u32 * 10_000
    }

    /// T5 minimum in microseconds.
    #[must_use]
    pub const fn t5_min_us(&self) -> u32 {
        self.t5_min_units_10ms as u32 * 10_000
    }

    /// T6 minimum in microseconds.
    #[must_use]
    pub const fn t6_min_us(&self) -> u32 {
        self.t6_min_units_10ms as u32 * 10_000
    }
}

/// One curve in a DisplayID Transfer Characteristics Data Block (Tag `0x0E`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DisplayIdTransferCurve {
    /// Sampled curve. Each delta is in 1/1023 units; the final 100% sample is
    /// implicit and is not stored.
    Sampled {
        /// Stored deltas, one byte each.
        deltas: Vec<u8>,
    },
    /// Four-parameter curve with coefficients A0-A3 and gamma.
    FourParameter {
        /// Coefficient A0.
        a0: u8,
        /// Coefficient A1.
        a1: u8,
        /// Coefficient A2.
        a2: u8,
        /// Coefficient A3.
        a3: u8,
        /// Gamma times 100 (wire byte plus 100; 100 = 1.00).
        gamma_x100: u16,
    },
}

/// DisplayID Transfer Characteristics Data Block (Tag `0x0E`).
///
/// The block identifier is carried in the high nibble of the data-block
/// revision; the low three bits must be revision `1`. Curves are stored in
/// source order. Sampled curves use a one-byte count that includes the implicit
/// final 100% sample; four-parameter curves always use a count of five and
/// store A0-A3 plus the gamma byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdTransferCharacteristics {
    /// Transfer-characteristics identifier (0..=15, revision high nibble).
    pub identifier: u8,
    /// First curve is the white transfer characteristic (flags bit 7).
    pub first_curve_is_white: bool,
    /// Individual response curves (flags bit 6).
    pub individual_response_curves: bool,
    /// Curves use the four-parameter form (flags bit 5).
    pub four_parameter_curves: bool,
    /// Curves in source order.
    pub curves: Vec<DisplayIdTransferCurve>,
}

/// Analog interface subtype of a DisplayID Display Interface Data Block (byte 0 low nibble).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdAnalogInterfaceType {
    /// Analog 15HD/VGA.
    Vga15Hd,
    /// Analog VESA NAVI-V (15HD).
    NaviV,
    /// Analog VESA NAVI-D.
    NaviD,
    /// Reserved subtype, preserved verbatim.
    Reserved(u8),
}

impl DisplayIdAnalogInterfaceType {
    const fn from_nibble(value: u8) -> Self {
        match value & 0x0F {
            0 => Self::Vga15Hd,
            1 => Self::NaviV,
            2 => Self::NaviD,
            other => Self::Reserved(other),
        }
    }

    const fn to_nibble(self) -> u8 {
        match self {
            Self::Vga15Hd => 0,
            Self::NaviV => 1,
            Self::NaviD => 2,
            Self::Reserved(value) => value & 0x0F,
        }
    }
}

/// Interface type of a DisplayID Display Interface Data Block (tag `0x0F` byte 0 high nibble).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdInterfaceType {
    /// Analog interface with a subtype in the low nibble.
    Analog(DisplayIdAnalogInterfaceType),
    /// LVDS.
    Lvds,
    /// TMDS.
    Tmds,
    /// RSDS.
    Rsds,
    /// DVI-D.
    DviD,
    /// DVI-I analog.
    DviIAnalog,
    /// DVI-I digital.
    DviIDigital,
    /// HDMI-A.
    HdmiA,
    /// HDMI-B.
    HdmiB,
    /// MDDI.
    Mddi,
    /// DisplayPort.
    DisplayPort,
    /// Proprietary digital interface.
    ProprietaryDigital,
    /// Reserved interface type, preserved verbatim.
    Reserved(u8),
}

impl DisplayIdInterfaceType {
    /// Split byte 0 into the interface type and its low-nibble value.
    const fn decode(byte: u8) -> (Self, u8) {
        let type_code = byte >> 4;
        let low = byte & 0x0F;
        let interface = match type_code {
            0x0 => Self::Analog(DisplayIdAnalogInterfaceType::from_nibble(low)),
            0x1 => Self::Lvds,
            0x2 => Self::Tmds,
            0x3 => Self::Rsds,
            0x4 => Self::DviD,
            0x5 => Self::DviIAnalog,
            0x6 => Self::DviIDigital,
            0x7 => Self::HdmiA,
            0x8 => Self::HdmiB,
            0x9 => Self::Mddi,
            0xA => Self::DisplayPort,
            0xB => Self::ProprietaryDigital,
            other => Self::Reserved(other),
        };
        (interface, low)
    }

    /// Interface type code for byte 0 bits 7:4.
    const fn type_code(self) -> u8 {
        match self {
            Self::Analog(_) => 0x0,
            Self::Lvds => 0x1,
            Self::Tmds => 0x2,
            Self::Rsds => 0x3,
            Self::DviD => 0x4,
            Self::DviIAnalog => 0x5,
            Self::DviIDigital => 0x6,
            Self::HdmiA => 0x7,
            Self::HdmiB => 0x8,
            Self::Mddi => 0x9,
            Self::DisplayPort => 0xA,
            Self::ProprietaryDigital => 0xB,
            Self::Reserved(value) => value & 0x0F,
        }
    }

    /// Low-nibble value for byte 0 (analog subtype, otherwise the link count is supplied separately).
    const fn low_nibble(self, link_count: u8) -> u8 {
        match self {
            Self::Analog(subtype) => subtype.to_nibble(),
            _ => link_count & 0x0F,
        }
    }
}

/// Content protection of a DisplayID Display Interface Data Block (byte 5 low nibble).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdContentProtection {
    /// No content protection.
    None,
    /// HDCP.
    Hdcp,
    /// DTCP.
    Dtcp,
    /// DPCP.
    Dpcp,
    /// Reserved type, preserved verbatim.
    Reserved(u8),
}

impl DisplayIdContentProtection {
    const fn from_nibble(value: u8) -> Self {
        match value & 0x0F {
            0 => Self::None,
            1 => Self::Hdcp,
            2 => Self::Dtcp,
            3 => Self::Dpcp,
            other => Self::Reserved(other),
        }
    }

    const fn to_nibble(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Hdcp => 1,
            Self::Dtcp => 2,
            Self::Dpcp => 3,
            Self::Reserved(value) => value & 0x0F,
        }
    }
}

/// Spread spectrum type of a DisplayID Display Interface Data Block (byte 7 bits 7:6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdSpreadSpectrum {
    /// No spread spectrum.
    None,
    /// Down spread.
    Down,
    /// Center spread.
    Center,
    /// Reserved type.
    Reserved,
}

impl DisplayIdSpreadSpectrum {
    const fn from_bits(value: u8) -> Self {
        match value & 0x03 {
            0 => Self::None,
            1 => Self::Down,
            2 => Self::Center,
            _ => Self::Reserved,
        }
    }

    const fn bits(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Down => 1,
            Self::Center => 2,
            Self::Reserved => 3,
        }
    }
}

/// DisplayID Display Interface Data Block (Tag `0x0F`, 10 payload bytes).
///
/// This is the DisplayID 1.x interface description block, distinct from the
/// 2.0 Display Interface Features block (Tag `0x26`). Bit-depth flag bytes use
/// the same bit positions as the corresponding 2.0 fields. Bytes 8-9 carry
/// LVDS/PDI-specific details; they are preserved in [`Self::raw`] and patched
/// fields are written back over the original payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdDisplayInterface {
    /// Interface type (byte 0 bits 7:4).
    pub interface_type: DisplayIdInterfaceType,
    /// Number of links (byte 0 bits 3:0) for non-analog interfaces; 0 for analog.
    pub link_count: u8,
    /// Interface standard major version (byte 1 bits 7:4).
    pub standard_version_major: u8,
    /// Interface standard minor version (byte 1 bits 3:0).
    pub standard_version_minor: u8,
    /// RGB bit-depth flags (byte 2): bit0=6bpc ... bit5=16bpc.
    pub rgb_bit_depths: u8,
    /// YCbCr 4:4:4 bit-depth flags (byte 3).
    pub ycbcr444_bit_depths: u8,
    /// YCbCr 4:2:2 bit-depth flags (byte 4): bit0=8bpc ... bit4=16bpc.
    pub ycbcr422_bit_depths: u8,
    /// Content protection type (byte 5 low nibble).
    pub content_protection: DisplayIdContentProtection,
    /// Content protection major version (byte 6 bits 7:4).
    pub content_protection_version_major: u8,
    /// Content protection minor version (byte 6 bits 3:0).
    pub content_protection_version_minor: u8,
    /// Spread spectrum type (byte 7 bits 7:6).
    pub spread_spectrum: DisplayIdSpreadSpectrum,
    /// Spread spectrum amount in tenths of a percent (byte 7 bits 3:0).
    pub spread_spectrum_tenths_percent: u8,
    /// Original payload bytes, including LVDS/PDI details and any tail.
    pub raw: Vec<u8>,
}

impl DisplayIdDisplayInterface {
    /// Return whether the given RGB bit depth (6, 8, 10, 12, 14, or 16 bpc) is supported.
    #[must_use]
    pub const fn supports_rgb_bpc(&self, bpc: u8) -> bool {
        bpc_444_supported(self.rgb_bit_depths, bpc)
    }

    /// Return whether the given YCbCr 4:4:4 bit depth is supported.
    #[must_use]
    pub const fn supports_ycbcr444_bpc(&self, bpc: u8) -> bool {
        bpc_444_supported(self.ycbcr444_bit_depths, bpc)
    }

    /// Return whether the given YCbCr 4:2:2 bit depth is supported.
    #[must_use]
    pub const fn supports_ycbcr422_bpc(&self, bpc: u8) -> bool {
        bpc_4xx_supported(self.ycbcr422_bit_depths, bpc)
    }
}

/// DisplayID Brightness Luminance Range Data Block (Tag `0x2E`, 6 payload bytes).
///
/// The payload holds three little-endian 16-bit IEEE 754 binary16
/// (half-precision) values in cd/m²: minimum SDR luminance (full coverage),
/// maximum suggested SDR luminance (full coverage), and maximum boost SDR
/// luminance. Bit patterns are stored verbatim so reserved or non-finite
/// values round-trip; the `*_nits` methods return `None` for negative,
/// infinite, or NaN patterns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdBrightnessLuminanceRange {
    /// Minimum SDR luminance (full coverage), half-precision bits (bytes 0..2).
    pub minimum_sdr_luminance: u16,
    /// Maximum suggested SDR luminance (full coverage), half-precision bits (bytes 2..4).
    pub maximum_suggested_sdr_luminance: u16,
    /// Maximum boost SDR luminance, half-precision bits (bytes 4..6).
    pub maximum_boost_sdr_luminance: u16,
}

impl DisplayIdBrightnessLuminanceRange {
    /// Minimum SDR luminance (full coverage) in cd/m², or `None` for negative,
    /// infinite, or NaN half-float patterns.
    #[must_use]
    pub fn minimum_sdr_luminance_nits(&self) -> Option<f32> {
        display_id_half_to_f32(self.minimum_sdr_luminance)
    }

    /// Maximum suggested SDR luminance (full coverage) in cd/m², or `None` for
    /// negative, infinite, or NaN half-float patterns.
    #[must_use]
    pub fn maximum_suggested_sdr_luminance_nits(&self) -> Option<f32> {
        display_id_half_to_f32(self.maximum_suggested_sdr_luminance)
    }

    /// Maximum boost SDR luminance in cd/m², or `None` for negative, infinite,
    /// or NaN half-float patterns.
    #[must_use]
    pub fn maximum_boost_sdr_luminance_nits(&self) -> Option<f32> {
        display_id_half_to_f32(self.maximum_boost_sdr_luminance)
    }
}

fn display_id_half_to_f32(bits: u16) -> Option<f32> {
    let exponent = (bits >> 10) & 0x1F;
    if bits & 0x8000 != 0 || exponent == 0x1F {
        return None;
    }
    let fraction = bits & 0x03FF;
    if exponent == 0 {
        Some(f32::from(fraction) * 2f32.powi(-24))
    } else {
        Some((1.0 + f32::from(fraction) / 1024.0) * 2f32.powi(i32::from(exponent) - 15))
    }
}

/// One DisplayID Adaptive Sync Data Block descriptor (tag `0x2B`).
///
/// Each descriptor stores fixed refresh-rate bounds and the maximum
/// single-frame duration changes in quarter-millisecond units. The block-level
/// descriptor size is six bytes plus a reserved tail of up to seven bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayIdAdaptiveSyncDescriptor {
    /// Native panel range (byte 0 bit 0).
    pub native_panel_range: bool,
    /// Average V-total mode (byte 0 bits 3:2): 0 = fixed, 1 = fixed and adaptive.
    pub average_v_total_mode: u8,
    /// Seamless transition support (byte 0 bit 4 is clear).
    pub seamless_transition_supported: bool,
    /// Maximum duration increase has no jitter impact (byte 0 bit 1).
    pub increase_without_jitter_impact: bool,
    /// Maximum duration decrease has no jitter impact (byte 0 bit 5).
    pub decrease_without_jitter_impact: bool,
    /// Maximum single-frame duration increase in quarter-milliseconds.
    pub max_duration_increase_units: u8,
    /// Minimum refresh rate in Hz (byte 2).
    pub min_refresh_hz: u8,
    /// Maximum refresh rate in Hz (1 + byte 3 + 256 * byte 4 bits 1:0).
    pub max_refresh_hz: u16,
    /// Maximum single-frame duration decrease in quarter-milliseconds.
    pub max_duration_decrease_units: u8,
    /// Reserved descriptor bytes after the six defined bytes.
    pub reserved: Vec<u8>,
}

impl DisplayIdAdaptiveSyncDescriptor {
    /// Maximum single-frame duration increase in microseconds.
    #[must_use]
    pub const fn max_duration_increase_us(&self) -> u32 {
        self.max_duration_increase_units as u32 * 250
    }

    /// Maximum single-frame duration decrease in microseconds.
    #[must_use]
    pub const fn max_duration_decrease_us(&self) -> u32 {
        self.max_duration_decrease_units as u32 * 250
    }
}

/// A DisplayID Type VIII enumerated timing code (part of tag 0x23).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayIdEnumeratedTiming {
    /// Timing code type: 0 = DMT, 1 = CTA VIC, 2 = HDMI VIC.
    pub code_type: u8,
    /// Timing code value.
    pub code: u16,
}

/// Ordering policy used when re-ordering DisplayID data blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayIdOrdering {
    /// Keep the source order; the block bytes are left unchanged.
    PreserveSourceOrder,
    /// Deterministically sort data blocks by tag, revision, then payload.
    Canonical,
}

/// Typed read-only views for DisplayID data blocks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DisplayIdDataBlockView {
    /// DisplayID 1.x or 2.x Product Identification Data Block.
    ProductIdentification {
        /// Decoded product identification fields.
        product: DisplayIdProductIdentification,
    },
    /// DisplayID 2.0 Display Parameters Data Block (Tag 0x21).
    DisplayParameters {
        /// Decoded display parameters.
        parameters: DisplayIdDisplayParameters,
    },
    /// DisplayID 1.x Display Parameters Data Block (Tag 0x01).
    DisplayParameters1x {
        /// Decoded legacy display parameters.
        parameters: DisplayIdDisplayParameters1x,
    },
    /// DisplayID Color Characteristics Data Block (Tag 0x02).
    ColorCharacteristics {
        /// Decoded color characteristics.
        characteristics: DisplayIdColorCharacteristics,
    },
    /// DisplayID 1.x Product Serial Number Data Block (Tag 0x0A).
    ProductSerialNumber {
        /// Decoded serial string payload.
        serial: DisplayIdStringBlock,
    },
    /// DisplayID 1.x General Purpose ASCII String Data Block (Tag 0x0B).
    GeneralPurposeAsciiString {
        /// Decoded application-defined string payload.
        text: DisplayIdStringBlock,
    },
    /// DisplayID Stereo Display Interface Data Block (Tag 0x10 or 0x27).
    StereoInterface {
        /// Decoded stereo viewing method and listed timing codes.
        interface: DisplayIdStereoInterface,
    },
    /// DisplayID Type I (1.x) or Type VII (2.x) detailed timings.
    DetailedTiming {
        /// Timing entries in source order.
        timings: Vec<DisplayIdDetailedTiming>,
    },
    /// DisplayID Display Interface Features (Tag 0x26).
    InterfaceFeatures {
        /// Decoded interface features.
        features: DisplayIdInterfaceFeatures,
    },
    /// DisplayID 2.0 Dynamic Video Timing Range Limits (Tag 0x25).
    DynamicVideoTimingRange {
        /// Decoded dynamic video timing range limits.
        range: DisplayIdDynamicVideoTimingRange,
    },
    /// DisplayID 1.x Video Timing Range Limits (Tag 0x09).
    VideoTimingRange1x {
        /// Decoded 1.x video timing range limits.
        range: DisplayIdVideoTimingRangeLimits,
    },
    /// DisplayID Type IX formula-based timings (Tag 0x24).
    FormulaTiming {
        /// Formula-based timing descriptors in source order.
        timings: Vec<DisplayIdFormulaTiming>,
    },
    /// DisplayID Type X formula-based timings (Tag 0x2A).
    TypeXTiming {
        /// Formula-based timing descriptors in source order.
        timings: Vec<DisplayIdTypeXTiming>,
    },
    /// DisplayID Adaptive Sync descriptors (Tag 0x2B).
    AdaptiveSync {
        /// Adaptive Sync descriptors in source order.
        descriptors: Vec<DisplayIdAdaptiveSyncDescriptor>,
    },
    /// DisplayID ContainerID block (Tag 0x29).
    ContainerId {
        /// Decoded container identifier.
        container: DisplayIdContainerId,
    },
    /// DisplayID Type II compressed timings (Tag 0x04).
    Type2Timing {
        /// Timing entries in source order.
        timings: Vec<DisplayIdType2Timing>,
    },
    /// DisplayID Type III short timings (Tag 0x05).
    Type3Timing {
        /// Timing entries in source order.
        timings: Vec<DisplayIdType3Timing>,
    },
    /// DisplayID Type V short timings (Tag 0x11).
    Type5Timing {
        /// Timing entries in source order.
        timings: Vec<DisplayIdType5Timing>,
    },
    /// DisplayID Type VI detailed timings (Tag 0x13).
    Type6Timing {
        /// Timing entries in source order.
        timings: Vec<DisplayIdType6Timing>,
    },
    /// DisplayID VESA DMT Standard Timing bitmap (Tag 0x07).
    VesaDmtTimings {
        /// Decoded presence bitmap.
        timings: DisplayIdVesaDmtTimings,
    },
    /// DisplayID CTA-861 VIC presence bitmap (Tag 0x08).
    CtaVicTimings {
        /// Decoded presence bitmap.
        timings: DisplayIdCtaVicTimings,
    },
    /// DisplayID vendor-specific data (Tag 0x7E in 2.0, Tag 0x7F in 1.x).
    VendorSpecific {
        /// Decoded OUI and vendor payload.
        vendor: DisplayIdVendorSpecific,
    },
    /// DisplayID Display Device Data Block (Tag 0x0C).
    DisplayDeviceData {
        /// Decoded display device fields.
        device: DisplayIdDisplayDeviceData,
    },
    /// DisplayID Interface Power Sequencing Data Block (Tag 0x0D).
    InterfacePowerSequencing {
        /// Decoded power-sequence ranges and minima.
        sequencing: DisplayIdInterfacePowerSequencing,
    },
    /// DisplayID Transfer Characteristics Data Block (Tag 0x0E).
    TransferCharacteristics {
        /// Decoded transfer-characteristics identifier, flags, and curves.
        characteristics: DisplayIdTransferCharacteristics,
    },
    /// DisplayID 1.x Display Interface Data Block (Tag 0x0F).
    DisplayInterface {
        /// Decoded interface type, version, bit depths, and protection fields.
        interface: DisplayIdDisplayInterface,
    },
    /// DisplayID Brightness Luminance Range Data Block (Tag 0x2E).
    BrightnessLuminanceRange {
        /// Decoded half-precision luminance range.
        range: DisplayIdBrightnessLuminanceRange,
    },
    /// DisplayID Type VIII enumerated timing codes (Tag 0x23).
    EnumeratedTiming {
        /// Timing code type (DMT / CTA VIC / HDMI VIC) shared by all codes.
        code_type: u8,
        /// Timing code size in bytes (1 or 2).
        code_size: u8,
        /// Timing code values in source order.
        codes: Vec<u16>,
    },
    /// DisplayID Tiled Display Topology (Tag 0x28 or Tag 0x12).
    TiledDisplayTopology {
        /// Decoded tiled display topology.
        topology: DisplayIdTiledDisplayTopology,
    },
    /// Embedded CTA data-block collection.
    Cta {
        /// Parsed CTA data blocks in source order.
        data_blocks: Vec<CtaDataBlock>,
        /// Original embedded CTA payload. Re-encoding the typed view uses the parsed
        /// blocks and may canonicalize padding or other unmodeled tail bytes.
        raw: Vec<u8>,
    },
    /// Any DisplayID tag not modeled by this version.
    Unknown {
        /// DisplayID data-block tag.
        tag: u8,
        /// Uninterpreted payload bytes.
        payload: Vec<u8>,
    },
}

/// Errors returned while encoding EDID extension structures.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExtensionWriteError {
    /// CTA data-block tag does not fit its three-bit field.
    InvalidCtaTag {
        /// Supplied tag.
        tag: u8,
    },
    /// CTA data-block payload exceeds its five-bit length field.
    CtaPayloadTooLong {
        /// Supplied length.
        length: usize,
        /// Maximum length.
        maximum: usize,
    },
    /// A CTA data block is shorter than the typed representation requires.
    CtaPayloadTooShort {
        /// CTA data-block tag.
        tag: u8,
        /// Supplied payload length.
        length: usize,
        /// Minimum representable payload length.
        minimum: usize,
    },
    /// A raw extended CTA payload has the wrong extended tag or is empty.
    InvalidCtaExtendedPayload {
        /// Expected extended tag.
        expected_tag: u8,
        /// Actual first byte, if present.
        actual_tag: Option<u8>,
        /// Supplied payload length.
        length: usize,
    },
    /// A CTA Native Video Resolution image-size layout is inconsistent.
    InvalidCtaNativeVideoResolutionLayout {
        /// Description of the invalid layout.
        reason: &'static str,
    },
    /// An HDMI Forum Source-Based Tone Mapping Data Block layout is invalid.
    InvalidCtaSbtmLayout {
        /// Description of the invalid layout.
        reason: &'static str,
    },
    /// A CTA Room Configuration Data Block layout is invalid.
    InvalidCtaRoomConfigurationLayout {
        /// Description of the invalid layout.
        reason: &'static str,
    },
    /// A CTA Speaker Location Data Block layout is invalid.
    InvalidCtaSpeakerLocationLayout {
        /// Description of the invalid layout.
        reason: &'static str,
    },
    /// A CTA DisplayID VTDB payload does not match its descriptor layout.
    InvalidCtaVtdbLength {
        /// CTA extended tag (`0x22` or `0x2A`).
        extended_tag: u8,
        /// Actual or supplied payload length.
        length: usize,
        /// Description of the invalid layout.
        reason: &'static str,
    },
    /// HDR luminance fields must be present as a contiguous prefix.
    InvalidCtaHdrLuminanceOrder,
    /// An HDR raw tail cannot be preserved after shortening its luminance prefix.
    InvalidCtaHdrRawTail,
    /// A CTA Video Identification Code cannot fit its seven-bit field.
    InvalidCtaVideoCode {
        /// Zero-based mode index.
        index: usize,
        /// Supplied VIC.
        vic: u8,
    },
    /// A CTA audio format cannot fit its four-bit field.
    InvalidCtaAudioFormat {
        /// Zero-based descriptor index.
        index: usize,
        /// Supplied format.
        format: u8,
    },
    /// A CTA audio channel count is outside 1..=8.
    InvalidCtaAudioChannels {
        /// Zero-based descriptor index.
        index: usize,
        /// Supplied channel count.
        channels: u8,
    },
    /// A CTA HDMI Audio Data Block maximum stream count is outside 1..=4.
    InvalidCtaHdmiAudioStreamCount {
        /// Supplied maximum stream count.
        count: u8,
    },
    /// A CTA HDMI Audio Data Block has more than seven 3D descriptors.
    InvalidCtaHdmiAudioDescriptorCount {
        /// Supplied descriptor count.
        count: usize,
    },
    /// A CTA HDMI Audio 3D descriptor channel count is outside 1..=32.
    InvalidCtaHdmiAudio3dChannels {
        /// Zero-based descriptor index.
        index: usize,
        /// Supplied channel count.
        channels: u8,
    },
    /// A CTA HDMI Audio Data Block must carry a 3D speaker allocation exactly
    /// when it carries 3D audio descriptors.
    InvalidCtaHdmiAudioLayout,
    /// A CTA audio descriptor uses the reserved sample-rate bit.
    InvalidCtaAudioSampleRates {
        /// Zero-based descriptor index.
        index: usize,
        /// Supplied mask.
        sample_rates: u8,
    },
    /// A CTA bitfield value is outside its encoded range.
    InvalidCtaField {
        /// Field name.
        field: &'static str,
        /// Supplied value.
        value: u8,
        /// Maximum value.
        maximum: u8,
    },
    /// A 16-bit CTA field value is outside its encoded range.
    InvalidCtaU16Field {
        /// Field name.
        field: &'static str,
        /// Supplied value.
        value: u16,
        /// Maximum value.
        maximum: u16,
    },
    /// A known CTA vendor-specific block has a different OUI than its typed variant.
    InvalidCtaVendorOui {
        /// Expected OUI in little-endian byte order.
        expected: [u8; 3],
        /// OUI found in the raw payload.
        actual: [u8; 3],
    },
    /// A vendor-specific TMDS rate is not representable in its five-MHz byte field.
    InvalidCtaVendorRate {
        /// Typed field name.
        field: &'static str,
        /// Supplied rate in MHz.
        value: u16,
    },
    /// A typed vendor-specific field cannot be represented by the raw payload shape.
    InvalidCtaVendorField {
        /// Typed field name.
        field: &'static str,
    },
    /// Minimum refresh rate exceeds maximum refresh rate or is zero.
    InvalidRefreshRateRange {
        /// Minimum refresh rate in Hz.
        min_refresh_hz: u8,
        /// Maximum refresh rate in Hz.
        max_refresh_hz: u8,
    },
    /// The complete CTA data-block collection does not fit before byte 127.
    CtaDataBlocksTooLong {
        /// Supplied collection length.
        length: usize,
        /// Maximum collection length.
        maximum: usize,
    },
    /// The CTA DTD collection exceeds available slots.
    CtaDtdsTooLong {
        /// Supplied DTD count.
        count: usize,
        /// Maximum slot count.
        maximum: usize,
    },
    /// A CTA DTD cannot be represented.
    CtaDtdInvalid {
        /// Zero-based DTD index.
        index: usize,
        /// Underlying error.
        source: crate::error::DtdError,
    },
    /// CTA's DTD offset is outside the block or does not match its layout.
    InvalidDtdOffset {
        /// Raw CTA DTD offset byte.
        offset: usize,
    },
    /// The complete DisplayID payload exceeds the available section space.
    DisplayIdPayloadTooLong {
        /// Supplied payload length.
        length: usize,
        /// Maximum representable payload length.
        maximum: usize,
    },
    /// The DisplayID payload is shorter than a typed representation requires.
    DisplayIdPayloadTooShort {
        /// DisplayID data-block tag.
        tag: u8,
        /// Supplied payload length.
        length: usize,
        /// Minimum representable payload length.
        minimum: usize,
    },
    /// A DisplayID timing field cannot be represented after the encoded minus-one transform.
    InvalidDisplayIdTimingField {
        /// DisplayID data-block tag.
        tag: u8,
        /// Zero-based timing index.
        index: usize,
        /// Field name.
        field: &'static str,
        /// Supplied value.
        value: u32,
        /// Largest representable decoded value.
        maximum: u32,
    },
    /// A Type I DisplayID pixel clock is not an integral number of 10-kHz units.
    InvalidDisplayIdPixelClock {
        /// Zero-based timing index.
        index: usize,
        /// Supplied pixel clock in kHz.
        value: u32,
    },
    /// A DisplayID data-block tag cannot be emitted by the canonical typed encoder.
    InvalidDisplayIdTag {
        /// Supplied tag.
        tag: u8,
    },
    /// A VESA DMT timing bitmap exceeds the ten-byte defined range.
    InvalidDisplayIdVesaDmtBitmapLength {
        /// Supplied bitmap length.
        length: usize,
        /// Maximum representable bitmap length.
        maximum: usize,
    },
    /// A DMT ID cannot be represented in a VESA DMT timing bitmap.
    InvalidDisplayIdDmtId {
        /// Supplied DMT ID.
        id: u8,
    },
    /// A CTA VIC timing bitmap exceeds the eight-byte defined range.
    InvalidDisplayIdCtaVicBitmapLength {
        /// Supplied bitmap length.
        length: usize,
        /// Maximum representable bitmap length.
        maximum: usize,
    },
    /// A CTA VIC cannot be represented in a CTA timing bitmap.
    InvalidDisplayIdVicCode {
        /// Supplied VIC.
        vic: u8,
    },
    /// A DisplayID Adaptive Sync block descriptor size is outside 6..=13 bytes.
    InvalidDisplayIdAdaptiveSyncSize {
        /// Derived descriptor size in bytes.
        size: usize,
    },
    /// DisplayID Adaptive Sync descriptors declare different reserved-tail lengths.
    InvalidDisplayIdAdaptiveSyncTailLength {
        /// Tail length declared by this descriptor.
        length: usize,
        /// Block-level tail length selected by the other descriptors.
        expected: usize,
    },
    /// A DisplayID Adaptive Sync refresh-rate range is invalid (zero or min > max).
    InvalidDisplayIdAdaptiveSyncRange {
        /// Minimum refresh rate in Hz.
        min_refresh_hz: u8,
        /// Maximum refresh rate in Hz.
        max_refresh_hz: u16,
    },
    /// An embedded CTA block could not be decoded and re-encoded through its typed view.
    InvalidDisplayIdEmbeddedCta {
        /// Underlying CTA parsing error.
        source: ExtensionError,
    },
    /// DisplayID Dynamic Video Timing Range has an invalid range (min > max or out of range).
    InvalidDisplayIdDynamicRange {
        /// DisplayID data-block tag.
        tag: u8,
        /// Detail description of the invalid range constraint.
        reason: &'static str,
    },
    /// A DisplayID interface feature field is out of its representable range.
    InvalidDisplayIdFeatureField {
        /// Field name.
        field: &'static str,
        /// Supplied value.
        value: u8,
        /// Maximum representable value.
        maximum: u8,
    },
    /// A DisplayID product-identification field is out of its representable range.
    InvalidDisplayIdProductField {
        /// Field name.
        field: &'static str,
        /// Supplied value.
        value: u32,
        /// Maximum representable value.
        maximum: u32,
    },
    /// A DisplayID Display Device Data Block field is out of its representable range.
    InvalidDisplayIdDisplayDeviceField {
        /// Field name.
        field: &'static str,
        /// Supplied value.
        value: u32,
        /// Maximum representable value.
        maximum: u32,
    },
    /// A DisplayID Interface Power Sequencing field is out of its representable range.
    InvalidDisplayIdPowerSequencingField {
        /// Field name.
        field: &'static str,
        /// Supplied value.
        value: u8,
        /// Maximum representable value.
        maximum: u8,
    },
    /// A DisplayID Transfer Characteristics field is out of its representable range.
    InvalidDisplayIdTransferCharacteristicsField {
        /// Field name.
        field: &'static str,
        /// Supplied value.
        value: u32,
        /// Maximum representable value.
        maximum: u32,
    },
    /// A DisplayID Transfer Characteristics curve cannot be encoded.
    InvalidDisplayIdTransferCurve {
        /// Zero-based curve index.
        index: usize,
        /// Description of the encoding constraint.
        reason: &'static str,
    },
    /// A DisplayID Display Interface field is out of its representable range.
    InvalidDisplayIdDisplayInterfaceField {
        /// Field name.
        field: &'static str,
        /// Supplied value.
        value: u32,
        /// Maximum representable value.
        maximum: u32,
    },
    /// A DisplayID Color Characteristics field is out of its representable range.
    InvalidDisplayIdColorCharacteristicsField {
        /// Field name.
        field: &'static str,
        /// Supplied value.
        value: u32,
        /// Maximum representable value.
        maximum: u32,
    },
    /// A DisplayID Color Characteristics block layout cannot be encoded.
    InvalidDisplayIdColorCharacteristicsLayout {
        /// Description of the invalid layout.
        reason: &'static str,
    },
    /// A DisplayID Stereo Display Interface field is out of its representable range.
    InvalidDisplayIdStereoField {
        /// Field name.
        field: &'static str,
        /// Supplied value.
        value: u32,
        /// Maximum representable value.
        maximum: u32,
    },
    /// A DisplayID Stereo Display Interface layout cannot be encoded.
    InvalidDisplayIdStereoLayout {
        /// Description of the invalid layout.
        reason: &'static str,
    },
    /// A DisplayID data-block layout cannot be re-read while re-ordering.
    InvalidDisplayIdLayout {
        /// Underlying read error.
        source: ExtensionError,
    },
    /// An HDR dynamic metadata entry cannot be represented.
    InvalidHdrDynamicMetadataEntry {
        /// Zero-based entry index.
        index: usize,
        /// Reason the entry is not representable.
        reason: &'static str,
    },
    /// The CTA extension has a malformed data-block collection or DTD layout.
    InvalidCtaLayout {
        /// Underlying structured CTA parsing error.
        source: ExtensionError,
    },
    /// The target block is not a CTA-861 extension.
    NotCta861,
    /// The target block is not a DisplayID extension.
    NotDisplayId,
}
impl std::fmt::Display for ExtensionWriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCtaTag { tag } => {
                write!(f, "CTA data-block tag {tag} exceeds the three-bit field")
            }
            Self::CtaPayloadTooLong { length, maximum } => write!(
                f,
                "CTA data-block payload length {length} exceeds the {maximum}-byte maximum"
            ),
            Self::InvalidCtaVideoCode { index, vic } => write!(
                f,
                "CTA video code {vic} at index {index} is outside 1..=127"
            ),
            Self::InvalidCtaAudioFormat { index, format } => write!(
                f,
                "CTA audio format {format} at index {index} is outside 1..=15"
            ),
            Self::InvalidCtaAudioChannels { index, channels } => write!(
                f,
                "CTA audio channel count {channels} at index {index} is outside 1..=8"
            ),
            Self::InvalidCtaHdmiAudioStreamCount { count } => write!(
                f,
                "CTA HDMI Audio max stream count {count} is outside 1..=4"
            ),
            Self::InvalidCtaHdmiAudioDescriptorCount { count } => write!(
                f,
                "CTA HDMI Audio 3D descriptor count {count} exceeds the 7-descriptor maximum"
            ),
            Self::InvalidCtaHdmiAudio3dChannels { index, channels } => write!(
                f,
                "CTA HDMI Audio 3D channel count {channels} at index {index} is outside 1..=32"
            ),
            Self::InvalidCtaHdmiAudioLayout => f.write_str(
                "CTA HDMI Audio 3D speaker allocation must be present exactly when 3D descriptors are present",
            ),
            Self::InvalidCtaAudioSampleRates {
                index,
                sample_rates,
            } => write!(
                f,
                "CTA audio sample-rate mask 0x{sample_rates:02X} at index {index} uses a reserved bit"
            ),
            Self::CtaPayloadTooShort {
                tag,
                length,
                minimum,
            } => write!(
                f,
                "CTA data-block tag {tag} payload length {length} is below minimum {minimum}"
            ),
            Self::InvalidCtaExtendedPayload {
                expected_tag,
                actual_tag,
                length,
            } => write!(
                f,
                "CTA extended payload length {length} has tag {actual_tag:?}, expected {expected_tag}"
            ),
            Self::InvalidCtaNativeVideoResolutionLayout { reason } => write!(
                f,
                "CTA Native Video Resolution block is not encodable: {reason}"
            ),
            Self::InvalidCtaSbtmLayout { reason } => write!(
                f,
                "CTA HDMI Forum Source-Based Tone Mapping block is not encodable: {reason}"
            ),
            Self::InvalidCtaRoomConfigurationLayout { reason } => write!(
                f,
                "CTA Room Configuration block is not encodable: {reason}"
            ),
            Self::InvalidCtaSpeakerLocationLayout { reason } => write!(
                f,
                "CTA Speaker Location block is not encodable: {reason}"
            ),
            Self::InvalidCtaVtdbLength {
                extended_tag,
                length,
                reason,
            } => write!(
                f,
                "CTA extended tag 0x{extended_tag:02X} VTDB length {length} is invalid: {reason}"
            ),
            Self::InvalidCtaVendorOui { expected, actual } => write!(
                f,
                "CTA vendor OUI {actual:02X?} does not match expected {expected:02X?}"
            ),
            Self::InvalidCtaVendorRate { field, value } => write!(
                f,
                "CTA vendor field {field} rate {value} MHz is not representable in 5-MHz units"
            ),
            Self::InvalidCtaVendorField { field } => {
                write!(
                    f,
                    "CTA vendor field {field} is not representable by the raw payload"
                )
            }
            Self::InvalidCtaHdrLuminanceOrder => {
                f.write_str("CTA HDR luminance fields must be a contiguous prefix")
            }
            Self::InvalidCtaHdrRawTail => f.write_str(
                "CTA HDR raw tail cannot be preserved after shortening the luminance prefix",
            ),
            Self::InvalidCtaField {
                field,
                value,
                maximum,
            } => write!(
                f,
                "CTA field {field} value {value} exceeds maximum {maximum}"
            ),
            Self::InvalidCtaU16Field {
                field,
                value,
                maximum,
            } => write!(
                f,
                "CTA field {field} value {value} exceeds maximum {maximum}"
            ),
            Self::InvalidRefreshRateRange {
                min_refresh_hz,
                max_refresh_hz,
            } => write!(
                f,
                "invalid refresh rate range: {min_refresh_hz} Hz .. {max_refresh_hz} Hz"
            ),
            Self::CtaDataBlocksTooLong { length, maximum } => write!(
                f,
                "CTA data-block collection length {length} exceeds the {maximum}-byte maximum"
            ),
            Self::CtaDtdsTooLong { count, maximum } => write!(
                f,
                "CTA DTD count {count} exceeds the {maximum}-slot maximum"
            ),
            Self::CtaDtdInvalid { index, source } => {
                write!(f, "CTA DTD {index} is invalid: {source}")
            }
            Self::InvalidDtdOffset { offset } => {
                write!(f, "CTA DTD offset {offset} is outside the extension")
            }
            Self::DisplayIdPayloadTooLong { length, maximum } => write!(
                f,
                "DisplayID payload length {length} exceeds the {maximum}-byte maximum"
            ),
            Self::DisplayIdPayloadTooShort {
                tag,
                length,
                minimum,
            } => write!(
                f,
                "DisplayID tag 0x{tag:02X} payload length {length} is below minimum {minimum}"
            ),
            Self::InvalidDisplayIdTimingField {
                tag,
                index,
                field,
                value,
                maximum,
            } => write!(
                f,
                "DisplayID tag 0x{tag:02X} timing {index} field {field} value {value} exceeds maximum {maximum}"
            ),
            Self::InvalidDisplayIdPixelClock { index, value } => write!(
                f,
                "DisplayID Type I timing {index} pixel clock {value} kHz is not a multiple of 10"
            ),
            Self::InvalidDisplayIdTag { tag } => {
                write!(
                    f,
                    "DisplayID tag 0x{tag:02X} is not supported by this typed encoder"
                )
            }
            Self::InvalidDisplayIdVesaDmtBitmapLength { length, maximum } => write!(
                f,
                "DisplayID VESA DMT bitmap length {length} exceeds maximum {maximum}"
            ),
            Self::InvalidDisplayIdDmtId { id } => write!(
                f,
                "DMT ID 0x{id:02X} is not representable in a DisplayID VESA DMT bitmap"
            ),
            Self::InvalidDisplayIdCtaVicBitmapLength { length, maximum } => write!(
                f,
                "DisplayID CTA VIC bitmap length {length} exceeds maximum {maximum}"
            ),
            Self::InvalidDisplayIdVicCode { vic } => write!(
                f,
                "CTA VIC {vic} is not representable in a DisplayID CTA timing bitmap"
            ),
            Self::InvalidDisplayIdAdaptiveSyncSize { size } => write!(
                f,
                "DisplayID Adaptive Sync descriptor size {size} is outside 6..=13 bytes"
            ),
            Self::InvalidDisplayIdAdaptiveSyncTailLength { length, expected } => write!(
                f,
                "DisplayID Adaptive Sync descriptor tail length {length} differs from block tail length {expected}"
            ),
            Self::InvalidDisplayIdAdaptiveSyncRange {
                min_refresh_hz,
                max_refresh_hz,
            } => write!(
                f,
                "invalid DisplayID Adaptive Sync range: {min_refresh_hz} Hz .. {max_refresh_hz} Hz"
            ),
            Self::InvalidDisplayIdDynamicRange { tag, reason } => write!(
                f,
                "DisplayID dynamic range data block 0x{tag:02X} has invalid range: {reason}"
            ),
            Self::InvalidDisplayIdFeatureField {
                field,
                value,
                maximum,
            } => write!(
                f,
                "DisplayID interface feature field {field} value {value} exceeds maximum {maximum}"
            ),
            Self::InvalidDisplayIdProductField {
                field,
                value,
                maximum,
            } => write!(
                f,
                "DisplayID product-identification field {field} value {value} exceeds maximum {maximum}"
            ),
            Self::InvalidDisplayIdDisplayDeviceField {
                field,
                value,
                maximum,
            } => write!(
                f,
                "DisplayID display device field {field} value {value} exceeds maximum {maximum}"
            ),
            Self::InvalidDisplayIdPowerSequencingField {
                field,
                value,
                maximum,
            } => write!(
                f,
                "DisplayID power sequencing field {field} value {value} exceeds maximum {maximum}"
            ),
            Self::InvalidDisplayIdTransferCharacteristicsField {
                field,
                value,
                maximum,
            } => write!(
                f,
                "DisplayID transfer characteristics field {field} value {value} exceeds maximum {maximum}"
            ),
            Self::InvalidDisplayIdTransferCurve { index, reason } => write!(
                f,
                "DisplayID transfer curve {index} is not encodable: {reason}"
            ),
            Self::InvalidDisplayIdDisplayInterfaceField {
                field,
                value,
                maximum,
            } => write!(
                f,
                "DisplayID display interface field {field} value {value} exceeds maximum {maximum}"
            ),
            Self::InvalidDisplayIdColorCharacteristicsField {
                field,
                value,
                maximum,
            } => write!(
                f,
                "DisplayID color characteristics field {field} value {value} exceeds maximum {maximum}"
            ),
            Self::InvalidDisplayIdColorCharacteristicsLayout { reason } => write!(
                f,
                "DisplayID color characteristics block is not encodable: {reason}"
            ),
            Self::InvalidDisplayIdStereoField {
                field,
                value,
                maximum,
            } => write!(
                f,
                "DisplayID stereo interface field {field} value {value} exceeds maximum {maximum}"
            ),
            Self::InvalidDisplayIdStereoLayout { reason } => write!(
                f,
                "DisplayID stereo interface block is not encodable: {reason}"
            ),
            Self::InvalidDisplayIdLayout { source } => {
                write!(f, "DisplayID data-block layout is invalid: {source}")
            }
            Self::InvalidHdrDynamicMetadataEntry { index, reason } => write!(
                f,
                "CTA HDR dynamic metadata entry {index} is invalid: {reason}"
            ),
            Self::InvalidCtaLayout { source } => {
                write!(f, "CTA extension layout is invalid: {source}")
            }
            Self::InvalidDisplayIdEmbeddedCta { source } => {
                write!(f, "embedded CTA data block is invalid: {source}")
            }
            Self::NotCta861 => f.write_str("block is not a CTA-861 extension"),
            Self::NotDisplayId => f.write_str("block is not a DisplayID extension"),
        }
    }
}

impl DisplayIdDataBlock {
    /// Encode this DisplayID data block with its three-byte header.
    pub fn encode(&self) -> Result<Vec<u8>, ExtensionWriteError> {
        if self.payload.len() > u8::MAX as usize {
            return Err(ExtensionWriteError::DisplayIdPayloadTooLong {
                length: self.payload.len(),
                maximum: u8::MAX as usize,
            });
        }
        let mut encoded = Vec::with_capacity(self.payload.len() + 3);
        encoded.extend_from_slice(&[self.tag, self.revision, self.payload.len() as u8]);
        encoded.extend_from_slice(&self.payload);
        Ok(encoded)
    }
}

const MAX_DISPLAY_ID_PAYLOAD: usize = 121;

fn check_display_id_payload_length(length: usize) -> Result<(), ExtensionWriteError> {
    if length > MAX_DISPLAY_ID_PAYLOAD {
        return Err(ExtensionWriteError::DisplayIdPayloadTooLong {
            length,
            maximum: MAX_DISPLAY_ID_PAYLOAD,
        });
    }
    Ok(())
}

impl std::error::Error for ExtensionWriteError {}

impl DisplayIdDataBlock {
    /// Decode this data block into a typed read-only view.
    pub fn view(&self) -> Result<DisplayIdDataBlockView, ExtensionError> {
        match self.tag {
            0x00 | 0x20 => Ok(DisplayIdDataBlockView::ProductIdentification {
                product: decode_product_identification(self)?,
            }),
            0x01 => Ok(DisplayIdDataBlockView::DisplayParameters1x {
                parameters: decode_display_parameters_1x(self)?,
            }),
            0x21 => Ok(DisplayIdDataBlockView::DisplayParameters {
                parameters: decode_display_parameters(self)?,
            }),
            0x02 => Ok(DisplayIdDataBlockView::ColorCharacteristics {
                characteristics: decode_color_characteristics(self)?,
            }),
            0x0A => Ok(DisplayIdDataBlockView::ProductSerialNumber {
                serial: DisplayIdStringBlock {
                    bytes: self.payload.clone(),
                },
            }),
            0x0B => Ok(DisplayIdDataBlockView::GeneralPurposeAsciiString {
                text: DisplayIdStringBlock {
                    bytes: self.payload.clone(),
                },
            }),
            0x10 | 0x27 => Ok(DisplayIdDataBlockView::StereoInterface {
                interface: decode_stereo_interface(self)?,
            }),
            0x03 => Ok(DisplayIdDataBlockView::DetailedTiming {
                timings: decode_detailed_timings(self, true)?,
            }),
            0x22 => Ok(DisplayIdDataBlockView::DetailedTiming {
                timings: decode_detailed_timings(self, false)?,
            }),
            0x0F => Ok(DisplayIdDataBlockView::DisplayInterface {
                interface: decode_display_interface(self)?,
            }),
            0x26 => Ok(DisplayIdDataBlockView::InterfaceFeatures {
                features: decode_interface_features(self)?,
            }),
            0x09 => Ok(DisplayIdDataBlockView::VideoTimingRange1x {
                range: decode_video_timing_range_limits(self)?,
            }),
            0x25 => Ok(DisplayIdDataBlockView::DynamicVideoTimingRange {
                range: decode_dynamic_video_timing_range(self)?,
            }),
            0x06 | 0x23 => Ok(DisplayIdDataBlockView::EnumeratedTiming {
                code_type: (self.revision & 0xC0) >> 6,
                code_size: if self.revision & 0x08 != 0 { 2 } else { 1 },
                codes: decode_enumerated_timing_codes(self)?,
            }),
            0x24 => Ok(DisplayIdDataBlockView::FormulaTiming {
                timings: decode_formula_timings(self)?,
            }),
            0x2A => Ok(DisplayIdDataBlockView::TypeXTiming {
                timings: decode_type_x_timings(self)?,
            }),
            0x2B => Ok(DisplayIdDataBlockView::AdaptiveSync {
                descriptors: decode_adaptive_sync(self)?,
            }),
            0x29 => Ok(DisplayIdDataBlockView::ContainerId {
                container: decode_container_id(self)?,
            }),
            0x04 => Ok(DisplayIdDataBlockView::Type2Timing {
                timings: decode_type2_timings(self)?,
            }),
            0x05 => Ok(DisplayIdDataBlockView::Type3Timing {
                timings: decode_type3_timings(self)?,
            }),
            0x11 => Ok(DisplayIdDataBlockView::Type5Timing {
                timings: decode_type5_timings(self)?,
            }),
            0x13 => Ok(DisplayIdDataBlockView::Type6Timing {
                timings: decode_type6_timings(self)?,
            }),
            0x07 => Ok(DisplayIdDataBlockView::VesaDmtTimings {
                timings: decode_vesa_dmt_timings(self),
            }),
            0x08 => Ok(DisplayIdDataBlockView::CtaVicTimings {
                timings: decode_cta_vic_timings(self),
            }),
            0x7E | 0x7F => Ok(DisplayIdDataBlockView::VendorSpecific {
                vendor: decode_vendor_specific(self)?,
            }),
            0x0C => Ok(DisplayIdDataBlockView::DisplayDeviceData {
                device: decode_display_device_data(self)?,
            }),
            0x0D => Ok(DisplayIdDataBlockView::InterfacePowerSequencing {
                sequencing: decode_interface_power_sequencing(self)?,
            }),
            0x0E => Ok(DisplayIdDataBlockView::TransferCharacteristics {
                characteristics: decode_transfer_characteristics(self)?,
            }),
            0x2E => Ok(DisplayIdDataBlockView::BrightnessLuminanceRange {
                range: decode_brightness_luminance_range(self)?,
            }),
            0x12 | 0x28 => Ok(DisplayIdDataBlockView::TiledDisplayTopology {
                topology: decode_tiled_display_topology(self)?,
            }),
            0x81 => {
                let raw = self.payload.clone();
                let data_blocks = parse_cta_data_blocks(&self.payload, 0, false)?;
                Ok(DisplayIdDataBlockView::Cta { data_blocks, raw })
            }
            tag => Ok(DisplayIdDataBlockView::Unknown {
                tag,
                payload: self.payload.clone(),
            }),
        }
    }
}

impl DisplayIdDataBlockView {
    /// Encode this typed view using its canonical DisplayID data-block tag.
    ///
    /// Use [`Self::to_data_block_with_tag`] when preserving the 1.x/2.x tag
    /// distinction matters for Product, Parameters, Timing, Stereo, or
    /// Vendor-Specific views.
    pub fn to_data_block(&self) -> Result<DisplayIdDataBlock, ExtensionWriteError> {
        let tag = match self {
            Self::ProductIdentification { .. } => 0x00,
            Self::DisplayParameters { .. } => 0x21,
            Self::DisplayParameters1x { .. } => 0x01,
            Self::ColorCharacteristics { .. } => 0x02,
            Self::ProductSerialNumber { .. } => 0x0A,
            Self::GeneralPurposeAsciiString { .. } => 0x0B,
            Self::StereoInterface { .. } => 0x27,
            Self::DetailedTiming { timings } => {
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
            }
            Self::InterfaceFeatures { .. } => 0x26,
            Self::DisplayInterface { .. } => 0x0F,
            Self::FormulaTiming { .. } => 0x24,
            Self::TypeXTiming { .. } => 0x2A,
            Self::AdaptiveSync { .. } => 0x2B,
            Self::ContainerId { .. } => 0x29,
            Self::Type2Timing { .. } => 0x04,
            Self::Type3Timing { .. } => 0x05,
            Self::Type5Timing { .. } => 0x11,
            Self::Type6Timing { .. } => 0x13,
            Self::VesaDmtTimings { .. } => 0x07,
            Self::CtaVicTimings { .. } => 0x08,
            Self::VendorSpecific { .. } => 0x7E,
            Self::DisplayDeviceData { .. } => 0x0C,
            Self::InterfacePowerSequencing { .. } => 0x0D,
            Self::TransferCharacteristics { .. } => 0x0E,
            Self::BrightnessLuminanceRange { .. } => 0x2E,
            Self::EnumeratedTiming { .. } => 0x23,
            Self::DynamicVideoTimingRange { .. } => 0x25,
            Self::VideoTimingRange1x { .. } => 0x09,
            Self::TiledDisplayTopology { .. } => 0x28,
            Self::Cta { .. } => 0x81,
            Self::Unknown { tag, .. } => *tag,
        };
        self.to_data_block_with_tag(tag)
    }

    /// Encode this typed view while explicitly selecting its DisplayID tag.
    pub fn to_data_block_with_tag(
        &self,
        tag: u8,
    ) -> Result<DisplayIdDataBlock, ExtensionWriteError> {
        match self {
            Self::ProductIdentification { product } if matches!(tag, 0x00 | 0x20) => {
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
            }
            Self::DisplayParameters1x { parameters } if tag == 0x01 => {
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
            }
            Self::DisplayParameters { parameters } if tag == 0x21 => {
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
            }
            Self::ColorCharacteristics { characteristics } if tag == 0x02 => {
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
                    DisplayIdColorPrimaries::ColorSpace(space) => {
                        (0usize, &[][..], Some(space.to_byte()))
                    }
                    DisplayIdColorPrimaries::Coordinates(points) => {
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
                if let Some(used) = color_characteristics_used_len(&characteristics.raw)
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
            }
            Self::ProductSerialNumber { serial } if tag == 0x0A => {
                check_display_id_payload_length(serial.bytes.len())?;
                Ok(DisplayIdDataBlock {
                    tag,
                    revision: 0,
                    payload: serial.bytes.clone(),
                })
            }
            Self::GeneralPurposeAsciiString { text } if tag == 0x0B => {
                check_display_id_payload_length(text.bytes.len())?;
                Ok(DisplayIdDataBlock {
                    tag,
                    revision: 0,
                    payload: text.bytes.clone(),
                })
            }
            Self::StereoInterface { interface } if matches!(tag, 0x10 | 0x27) => {
                encode_stereo_interface(interface, tag)
            }
            Self::DetailedTiming { timings } if matches!(tag, 0x03 | 0x22) => {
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
            }
            Self::Cta { data_blocks, .. } if tag == 0x81 => {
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
            }
            Self::Unknown {
                tag: original,
                payload,
            } if original == &tag => {
                check_display_id_payload_length(payload.len())?;
                Ok(DisplayIdDataBlock {
                    tag,
                    revision: 0,
                    payload: payload.clone(),
                })
            }
            Self::InterfaceFeatures { features } if tag == 0x26 => {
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
            }
            Self::DisplayInterface { interface } if tag == 0x0F => {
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
                payload[1] =
                    (interface.standard_version_major << 4) | interface.standard_version_minor;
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
            }
            Self::TiledDisplayTopology { topology } if matches!(tag, 0x12 | 0x28) => {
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
            }
            Self::EnumeratedTiming {
                code_type,
                code_size,
                codes,
            } if matches!(tag, 0x06 | 0x23) => {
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
            }
            Self::FormulaTiming { timings } if tag == 0x24 => {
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
            }
            Self::TypeXTiming { timings } if tag == 0x2A => {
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
                    let refresh =
                        encode_field("v_refresh_hz", u32::from(timing.v_refresh_hz), 1024)?;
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
            }
            Self::AdaptiveSync { descriptors } if tag == 0x2B => {
                encode_adaptive_sync_descriptors(descriptors, tag)
            }
            Self::ContainerId { container } if tag == 0x29 => Ok(DisplayIdDataBlock {
                tag,
                revision: 0,
                payload: container.id.to_vec(),
            }),
            Self::DynamicVideoTimingRange { range } if tag == 0x25 => {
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
            }
            Self::VideoTimingRange1x { range } if tag == 0x09 => {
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
            }
            Self::Type2Timing { timings } if tag == 0x04 => {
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
            }
            Self::Type3Timing { timings } if tag == 0x05 => {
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
            }
            Self::Type5Timing { timings } if tag == 0x11 => {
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
            }
            Self::Type6Timing { timings } if tag == 0x13 => {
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
            }
            Self::VesaDmtTimings { timings } if tag == 0x07 => {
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
            }
            Self::CtaVicTimings { timings } if tag == 0x08 => {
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
            }
            Self::VendorSpecific { vendor } if matches!(tag, 0x7E | 0x7F) => {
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
            }
            Self::DisplayDeviceData { device } if tag == 0x0C => {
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
            }
            Self::InterfacePowerSequencing { sequencing } if tag == 0x0D => {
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
            }
            Self::BrightnessLuminanceRange { range } if tag == 0x2E => {
                let mut payload = Vec::with_capacity(6);
                payload.extend_from_slice(&range.minimum_sdr_luminance.to_le_bytes());
                payload.extend_from_slice(&range.maximum_suggested_sdr_luminance.to_le_bytes());
                payload.extend_from_slice(&range.maximum_boost_sdr_luminance.to_le_bytes());
                Ok(DisplayIdDataBlock {
                    tag,
                    revision: 0,
                    payload,
                })
            }
            Self::TransferCharacteristics { characteristics } if tag == 0x0E => {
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
                            DisplayIdTransferCurve::FourParameter {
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
                        (false, DisplayIdTransferCurve::Sampled { deltas }) => {
                            if deltas.len() > 254 {
                                return Err(ExtensionWriteError::InvalidDisplayIdTransferCurve {
                                    index,
                                    reason: "sampled curve has more than 254 deltas",
                                });
                            }
                            payload.push((deltas.len() + 1) as u8);
                            payload.extend_from_slice(deltas);
                        }
                        (true, DisplayIdTransferCurve::Sampled { .. }) => {
                            return Err(ExtensionWriteError::InvalidDisplayIdTransferCurve {
                                index,
                                reason: "four-parameter flag requires four-parameter curves",
                            });
                        }
                        (false, DisplayIdTransferCurve::FourParameter { .. }) => {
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
            }
            _ => Err(ExtensionWriteError::InvalidDisplayIdTag { tag }),
        }
    }
}

fn encode_stereo_interface(
    interface: &DisplayIdStereoInterface,
    tag: u8,
) -> Result<DisplayIdDataBlock, ExtensionWriteError> {
    let (method_code, parameters) = match &interface.method {
        DisplayIdStereoMethod::FieldSequential { lr_polarity_0_1 } => {
            (0, vec![u8::from(*lr_polarity_0_1)])
        }
        DisplayIdStereoMethod::SideBySide {
            right_eye_in_left_half,
        } => (1, vec![u8::from(*right_eye_in_left_half)]),
        DisplayIdStereoMethod::PixelInterleaved { pattern } => (2, pattern.to_vec()),
        DisplayIdStereoMethod::DualInterface {
            right_eye,
            mirroring,
        } => (3, vec![u8::from(*right_eye) | (mirroring.code() << 1)]),
        DisplayIdStereoMethod::MultiView {
            views,
            interleaving_method,
        } => (4, vec![*views, *interleaving_method]),
        DisplayIdStereoMethod::StackedFrame {
            right_eye_in_top_half,
        } => (5, vec![u8::from(*right_eye_in_top_half)]),
        DisplayIdStereoMethod::Proprietary { parameters } => (0xFF, parameters.clone()),
        DisplayIdStereoMethod::Reserved { code, parameters } => {
            if *code <= 5 || *code == 0xFF {
                return Err(ExtensionWriteError::InvalidDisplayIdStereoLayout {
                    reason: "reserved stereo method uses a defined method code",
                });
            }
            (*code, parameters.clone())
        }
    };
    let method_block_len = 1 + parameters.len();
    if method_block_len > usize::from(u8::MAX) {
        return Err(ExtensionWriteError::InvalidDisplayIdStereoField {
            field: "method_block_length",
            value: method_block_len as u32,
            maximum: u32::from(u8::MAX),
        });
    }
    let mut payload = Vec::with_capacity(method_block_len + 1);
    payload.push(method_block_len as u8);
    payload.push(method_code);
    payload.extend_from_slice(&parameters);
    if interface.timing_scope.has_timing_codes() {
        for group in &interface.timing_codes {
            if group.code_type > 3 {
                return Err(ExtensionWriteError::InvalidDisplayIdStereoField {
                    field: "code_type",
                    value: u32::from(group.code_type),
                    maximum: 3,
                });
            }
            if group.codes.len() > 31 {
                return Err(ExtensionWriteError::InvalidDisplayIdStereoField {
                    field: "timing_code_count",
                    value: group.codes.len() as u32,
                    maximum: 31,
                });
            }
            payload.push((group.code_type << 6) | group.codes.len() as u8);
            payload.extend_from_slice(&group.codes);
        }
    } else if !interface.timing_codes.is_empty() {
        return Err(ExtensionWriteError::InvalidDisplayIdStereoLayout {
            reason: "timing codes require a timing scope that lists them",
        });
    }
    check_display_id_payload_length(payload.len())?;
    Ok(DisplayIdDataBlock {
        tag,
        revision: (interface.timing_scope.bits() << 6) | 1,
        payload,
    })
}

fn encode_display_id_timing(
    timing: &DisplayIdDetailedTiming,
    index: usize,
    type_one: bool,
    tag: u8,
    block_revision: u8,
) -> Result<[u8; 20], ExtensionWriteError> {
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
        Ok((value - 1) as u16)
    };
    let pixel_unit = if type_one {
        if timing.pixel_clock_khz == 0 || !timing.pixel_clock_khz.is_multiple_of(10) {
            return Err(ExtensionWriteError::InvalidDisplayIdPixelClock {
                index,
                value: timing.pixel_clock_khz,
            });
        }
        timing.pixel_clock_khz / 10
    } else {
        timing.pixel_clock_khz
    };
    const MAX_PIXEL_UNIT: u32 = 0x0100_0000;
    if !(1..=MAX_PIXEL_UNIT).contains(&pixel_unit) {
        return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
            tag,
            index,
            field: "pixel_clock_khz",
            value: timing.pixel_clock_khz,
            maximum: if type_one {
                MAX_PIXEL_UNIT * 10
            } else {
                MAX_PIXEL_UNIT
            },
        });
    }
    let h_active = encode_field("h_active", timing.h_active, 65_536)?;
    let h_blank = encode_field("h_blank", timing.h_blank, 65_536)?;
    let h_offset = encode_field("h_sync_offset", timing.h_sync_offset, 32_768)?;
    let h_width = encode_field("h_sync_width", timing.h_sync_width, 65_536)?;
    let v_active = encode_field("v_active", timing.v_active, 65_536)?;
    let v_blank = encode_field("v_blank", timing.v_blank, 65_536)?;
    let v_offset = encode_field("v_sync_offset", timing.v_sync_offset, 32_768)?;
    let v_width = encode_field("v_sync_width", timing.v_sync_width, 65_536)?;
    let mut bytes = [0u8; 20];
    let clock = (pixel_unit - 1).to_le_bytes();
    bytes[0..3].copy_from_slice(&clock[..3]);
    let byte3 = timing.aspect_ratio.nibble()
        | (u8::from(timing.interlaced) << 4)
        | (timing.stereo_3d.bits() << 5)
        | (u8::from(if block_revision < 2 {
            timing.preferred
        } else {
            timing.ycbcr420
        }) << 7);
    bytes[3] = byte3;
    bytes[4..6].copy_from_slice(&h_active.to_le_bytes());
    bytes[6..8].copy_from_slice(&h_blank.to_le_bytes());
    bytes[8..10]
        .copy_from_slice(&(h_offset | (u16::from(timing.h_sync_positive) << 15)).to_le_bytes());
    bytes[10..12].copy_from_slice(&h_width.to_le_bytes());
    bytes[12..14].copy_from_slice(&v_active.to_le_bytes());
    bytes[14..16].copy_from_slice(&v_blank.to_le_bytes());
    bytes[16..18]
        .copy_from_slice(&(v_offset | (u16::from(timing.v_sync_positive) << 15)).to_le_bytes());
    bytes[18..20].copy_from_slice(&v_width.to_le_bytes());
    Ok(bytes)
}

fn encode_adaptive_sync_descriptors(
    descriptors: &[DisplayIdAdaptiveSyncDescriptor],
    tag: u8,
) -> Result<DisplayIdDataBlock, ExtensionWriteError> {
    if descriptors.is_empty() {
        return Err(ExtensionWriteError::DisplayIdPayloadTooShort {
            tag,
            length: 0,
            minimum: 6,
        });
    }
    let extra_len = descriptors
        .iter()
        .map(|descriptor| descriptor.reserved.len())
        .max()
        .unwrap_or(0);
    if extra_len > 7 {
        return Err(ExtensionWriteError::InvalidDisplayIdAdaptiveSyncSize {
            size: 6 + extra_len,
        });
    }
    let mut payload = Vec::with_capacity(descriptors.len() * (6 + extra_len));
    for descriptor in descriptors {
        if descriptor.reserved.len() != extra_len {
            return Err(
                ExtensionWriteError::InvalidDisplayIdAdaptiveSyncTailLength {
                    length: descriptor.reserved.len(),
                    expected: extra_len,
                },
            );
        }
        if descriptor.average_v_total_mode > 3 {
            return Err(ExtensionWriteError::InvalidDisplayIdFeatureField {
                field: "average_v_total_mode",
                value: descriptor.average_v_total_mode,
                maximum: 3,
            });
        }
        if descriptor.min_refresh_hz == 0
            || u16::from(descriptor.min_refresh_hz) > descriptor.max_refresh_hz
            || descriptor.max_refresh_hz > 1024
        {
            return Err(ExtensionWriteError::InvalidDisplayIdAdaptiveSyncRange {
                min_refresh_hz: descriptor.min_refresh_hz,
                max_refresh_hz: descriptor.max_refresh_hz,
            });
        }
        let flags = u8::from(descriptor.native_panel_range)
            | (descriptor.average_v_total_mode << 2)
            | (u8::from(!descriptor.seamless_transition_supported) << 4)
            | (u8::from(descriptor.increase_without_jitter_impact) << 1)
            | (u8::from(descriptor.decrease_without_jitter_impact) << 5);
        let stored_max = descriptor.max_refresh_hz - 1;
        payload.push(flags);
        payload.push(descriptor.max_duration_increase_units);
        payload.push(descriptor.min_refresh_hz);
        payload.push((stored_max & 0xFF) as u8);
        payload.push(((stored_max >> 8) & 0x03) as u8);
        payload.push(descriptor.max_duration_decrease_units);
        payload.extend_from_slice(&descriptor.reserved);
    }
    check_display_id_payload_length(payload.len())?;
    Ok(DisplayIdDataBlock {
        tag,
        revision: (extra_len as u8) << 4,
        payload,
    })
}

fn type6_timing_len(timing: &DisplayIdType6Timing) -> usize {
    if timing.size_info.is_some() { 17 } else { 14 }
}

fn encode_type2_timing(
    timing: &DisplayIdType2Timing,
    index: usize,
    tag: u8,
) -> Result<[u8; 11], ExtensionWriteError> {
    if timing.pixel_clock_khz == 0 || !timing.pixel_clock_khz.is_multiple_of(10) {
        return Err(ExtensionWriteError::InvalidDisplayIdPixelClock {
            index,
            value: timing.pixel_clock_khz,
        });
    }
    let pixel_unit = timing.pixel_clock_khz / 10;
    if !(1..=0x0100_0000).contains(&pixel_unit) {
        return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
            tag,
            index,
            field: "pixel_clock_khz",
            value: timing.pixel_clock_khz,
            maximum: 0x0100_0000 * 10,
        });
    }
    let granule8 = |field: &'static str, value: u32, maximum_mantissa: u32| {
        let maximum = 8 + 8 * maximum_mantissa;
        if value < 8 || value > maximum || !(value - 8).is_multiple_of(8) {
            return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
                tag,
                index,
                field,
                value,
                maximum,
            });
        }
        Ok((value - 8) / 8)
    };
    let minus_one =
        |field: &'static str, value: u32, maximum: u32| -> Result<u32, ExtensionWriteError> {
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
    let h_active = granule8("h_active", timing.h_active, 511)?;
    let h_blank = granule8("h_blank", timing.h_blank, 127)?;
    let h_offset = granule8("h_sync_offset", timing.h_sync_offset, 15)?;
    let h_width = granule8("h_sync_width", timing.h_sync_width, 15)?;
    let v_active = minus_one("v_active", timing.v_active, 4096)?;
    let v_blank = minus_one("v_blank", timing.v_blank, 256)?;
    let v_offset = minus_one("v_sync_offset", timing.v_sync_offset, 16)?;
    let v_width = minus_one("v_sync_width", timing.v_sync_width, 16)?;
    let mut bytes = [0u8; 11];
    bytes[0..3].copy_from_slice(&(pixel_unit - 1).to_le_bytes()[..3]);
    bytes[3] = (u8::from(timing.preferred) << 7)
        | (timing.stereo_3d.bits() << 5)
        | (u8::from(timing.interlaced) << 4)
        | (u8::from(timing.h_sync_positive) << 3)
        | (u8::from(timing.v_sync_positive) << 2);
    bytes[4] = (h_active & 0xFF) as u8;
    bytes[5] = (((h_active >> 8) & 0x01) as u8) | (((h_blank & 0x7F) as u8) << 1);
    bytes[6] = (((h_offset & 0x0F) as u8) << 4) | ((h_width & 0x0F) as u8);
    bytes[7] = (v_active & 0xFF) as u8;
    bytes[8] = ((v_active >> 8) & 0x0F) as u8;
    bytes[9] = v_blank as u8;
    bytes[10] = (((v_offset & 0x0F) as u8) << 4) | ((v_width & 0x0F) as u8);
    Ok(bytes)
}

fn encode_type3_timing(
    timing: &DisplayIdType3Timing,
    index: usize,
    tag: u8,
) -> Result<[u8; 3], ExtensionWriteError> {
    if timing.h_active < 8 || timing.h_active > 2048 || !(timing.h_active - 8).is_multiple_of(8) {
        return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
            tag,
            index,
            field: "h_active",
            value: timing.h_active,
            maximum: 2048,
        });
    }
    if timing.cvt_formula > 7 {
        return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
            tag,
            index,
            field: "cvt_formula",
            value: u32::from(timing.cvt_formula),
            maximum: 7,
        });
    }
    if !(1..=128).contains(&timing.refresh_hz) {
        return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
            tag,
            index,
            field: "refresh_hz",
            value: u32::from(timing.refresh_hz),
            maximum: 128,
        });
    }
    Ok([
        (u8::from(timing.preferred) << 7)
            | ((timing.cvt_formula & 0x07) << 4)
            | timing.aspect_ratio.nibble(),
        ((timing.h_active - 8) / 8) as u8,
        (u8::from(timing.interlaced) << 7) | ((timing.refresh_hz - 1) & 0x7F) as u8,
    ])
}

fn encode_type5_timing(
    timing: &DisplayIdType5Timing,
    index: usize,
    tag: u8,
) -> Result<[u8; 7], ExtensionWriteError> {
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
    let refresh = encode_field("v_refresh_hz", u32::from(timing.v_refresh_hz), 256)?;
    if timing.formula > 3 {
        return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
            tag,
            index,
            field: "formula",
            value: u32::from(timing.formula),
            maximum: 3,
        });
    }
    if timing.reserved_bits > 3 {
        return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
            tag,
            index,
            field: "reserved_bits",
            value: u32::from(timing.reserved_bits),
            maximum: 3,
        });
    }
    let options = (u8::from(timing.preferred) << 7)
        | (timing.stereo_3d.bits() << 5)
        | (u8::from(timing.ntsc_refresh) << 4)
        | (timing.reserved_bits << 2)
        | timing.formula;
    let mut bytes = [0u8; 7];
    bytes[0] = options;
    bytes[1] = timing.reserved_byte;
    bytes[2..4].copy_from_slice(&(h_active as u16).to_le_bytes());
    bytes[4..6].copy_from_slice(&(v_active as u16).to_le_bytes());
    bytes[6] = refresh as u8;
    Ok(bytes)
}

fn encode_type6_timing(
    timing: &DisplayIdType6Timing,
    index: usize,
    tag: u8,
) -> Result<Vec<u8>, ExtensionWriteError> {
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
    let pixel = encode_field("pixel_clock_khz", timing.pixel_clock_khz, 0x40_0000)?;
    let h_active = encode_field("h_active", timing.h_active, 32_768)?;
    let h_blank = encode_field("h_blank", timing.h_blank, 4096)?;
    let h_offset = encode_field("h_sync_offset", timing.h_sync_offset, 4096)?;
    let h_width = encode_field("h_sync_width", timing.h_sync_width, 256)?;
    let v_active = encode_field("v_active", timing.v_active, 32_768)?;
    let v_blank = encode_field("v_blank", timing.v_blank, 256)?;
    let v_offset = encode_field("v_sync_offset", timing.v_sync_offset, 256)?;
    let v_width = encode_field("v_sync_width", timing.v_sync_width, 16)?;
    if let Some(size_info) = timing.size_info {
        if size_info.vertical_size_stored > 4095 {
            return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
                tag,
                index,
                field: "vertical_size_stored",
                value: u32::from(size_info.vertical_size_stored),
                maximum: 4095,
            });
        }
        if size_info.size_multiplier_minus1 > 15 {
            return Err(ExtensionWriteError::InvalidDisplayIdTimingField {
                tag,
                index,
                field: "size_multiplier_minus1",
                value: u32::from(size_info.size_multiplier_minus1),
                maximum: 15,
            });
        }
    }
    let mut bytes = vec![0u8; type6_timing_len(timing)];
    let clock =
        pixel | (u32::from(timing.size_info.is_some()) << 22) | (u32::from(timing.preferred) << 23);
    bytes[0..3].copy_from_slice(&clock.to_le_bytes()[..3]);
    let h_word = h_active | (u32::from(timing.h_sync_positive) << 15);
    bytes[3..5].copy_from_slice(&(h_word as u16).to_le_bytes());
    let v_word = v_active | (u32::from(timing.v_sync_positive) << 15);
    bytes[5..7].copy_from_slice(&(v_word as u16).to_le_bytes());
    bytes[7] = (h_blank & 0xFF) as u8;
    bytes[8] = (h_offset & 0xFF) as u8;
    bytes[9] = (((h_blank >> 8) & 0x0F) as u8) | ((((h_offset >> 8) & 0x0F) as u8) << 4);
    bytes[10] = h_width as u8;
    bytes[11] = v_blank as u8;
    bytes[12] = v_offset as u8;
    bytes[13] = ((v_width & 0x0F) as u8)
        | (timing.stereo_3d.bits() << 5)
        | (u8::from(timing.interlaced) << 7);
    if let Some(size_info) = timing.size_info {
        bytes[14] = size_info.aspect_multiplier_raw;
        bytes[15] = (size_info.vertical_size_stored & 0xFF) as u8;
        bytes[16] = ((size_info.size_multiplier_minus1 & 0x0F) << 4)
            | (((size_info.vertical_size_stored >> 8) & 0x0F) as u8);
    }
    Ok(bytes)
}

fn decode_detailed_timings(
    block: &DisplayIdDataBlock,
    type_one: bool,
) -> Result<Vec<DisplayIdDetailedTiming>, ExtensionError> {
    if block.payload.is_empty() || !block.payload.len().is_multiple_of(20) {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: 20,
            multiple: 20,
        });
    }
    let block_revision = block.revision & 0x07;
    let mut timings = Vec::with_capacity(block.payload.len() / 20);
    for bytes in block.payload.as_chunks::<20>().0 {
        let pixel_clock = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]) + 1;
        let hsync = u16::from_le_bytes([bytes[8], bytes[9]]);
        let vsync = u16::from_le_bytes([bytes[16], bytes[17]]);
        let clock_multiplier = if type_one { 10 } else { 1 };
        let byte3 = bytes[3];
        let bit7 = byte3 & 0x80 != 0;
        timings.push(DisplayIdDetailedTiming {
            pixel_clock_khz: pixel_clock * clock_multiplier,
            h_active: u16::from_le_bytes([bytes[4], bytes[5]]) as u32 + 1,
            h_blank: u16::from_le_bytes([bytes[6], bytes[7]]) as u32 + 1,
            h_sync_offset: (hsync & 0x7FFF) as u32 + 1,
            h_sync_width: u16::from_le_bytes([bytes[10], bytes[11]]) as u32 + 1,
            v_active: u16::from_le_bytes([bytes[12], bytes[13]]) as u32 + 1,
            v_blank: u16::from_le_bytes([bytes[14], bytes[15]]) as u32 + 1,
            v_sync_offset: (vsync & 0x7FFF) as u32 + 1,
            v_sync_width: u16::from_le_bytes([bytes[18], bytes[19]]) as u32 + 1,
            h_sync_positive: hsync & 0x8000 != 0,
            v_sync_positive: vsync & 0x8000 != 0,
            aspect_ratio: DisplayIdAspectRatio::from_nibble(byte3 & 0x0F),
            interlaced: byte3 & 0x10 != 0,
            stereo_3d: DisplayIdStereo3d::from_bits((byte3 >> 5) & 0x03),
            preferred: block_revision < 2 && bit7,
            ycbcr420: block_revision >= 2 && bit7,
        });
    }
    Ok(timings)
}

fn decode_type2_timings(
    block: &DisplayIdDataBlock,
) -> Result<Vec<DisplayIdType2Timing>, ExtensionError> {
    if block.payload.is_empty() || !block.payload.len().is_multiple_of(11) {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: 11,
            multiple: 11,
        });
    }
    let mut timings = Vec::with_capacity(block.payload.len() / 11);
    for bytes in block.payload.as_chunks::<11>().0 {
        let flags = bytes[3];
        let pixel_unit = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]) + 1;
        timings.push(DisplayIdType2Timing {
            pixel_clock_khz: pixel_unit * 10,
            h_active: 8 + 8 * (u32::from(bytes[4]) | (u32::from(bytes[5] & 0x01) << 8)),
            h_blank: 8 + 8 * u32::from((bytes[5] >> 1) & 0x7F),
            h_sync_offset: 8 + 8 * u32::from((bytes[6] >> 4) & 0x0F),
            h_sync_width: 8 + 8 * u32::from(bytes[6] & 0x0F),
            v_active: 1 + u32::from(bytes[7]) + (u32::from(bytes[8] & 0x0F) << 8),
            v_blank: 1 + u32::from(bytes[9]),
            v_sync_offset: 1 + u32::from((bytes[10] >> 4) & 0x0F),
            v_sync_width: 1 + u32::from(bytes[10] & 0x0F),
            h_sync_positive: flags & 0x08 != 0,
            v_sync_positive: flags & 0x04 != 0,
            interlaced: flags & 0x10 != 0,
            stereo_3d: DisplayIdStereo3d::from_bits((flags >> 5) & 0x03),
            preferred: flags & 0x80 != 0,
        });
    }
    Ok(timings)
}

fn decode_type3_timings(
    block: &DisplayIdDataBlock,
) -> Result<Vec<DisplayIdType3Timing>, ExtensionError> {
    if block.payload.is_empty() || !block.payload.len().is_multiple_of(3) {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: 3,
            multiple: 3,
        });
    }
    let mut timings = Vec::with_capacity(block.payload.len() / 3);
    for bytes in block.payload.as_chunks::<3>().0 {
        timings.push(DisplayIdType3Timing {
            h_active: 8 + 8 * u32::from(bytes[1]),
            aspect_ratio: DisplayIdAspectRatio::from_nibble(bytes[0] & 0x0F),
            cvt_formula: (bytes[0] >> 4) & 0x07,
            refresh_hz: u16::from(bytes[2] & 0x7F) + 1,
            interlaced: bytes[2] & 0x80 != 0,
            preferred: bytes[0] & 0x80 != 0,
        });
    }
    Ok(timings)
}

fn decode_type5_timings(
    block: &DisplayIdDataBlock,
) -> Result<Vec<DisplayIdType5Timing>, ExtensionError> {
    if block.payload.is_empty() || !block.payload.len().is_multiple_of(7) {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: 7,
            multiple: 7,
        });
    }
    let mut timings = Vec::with_capacity(block.payload.len() / 7);
    for bytes in block.payload.as_chunks::<7>().0 {
        let options = bytes[0];
        timings.push(DisplayIdType5Timing {
            h_active: u32::from(u16::from_le_bytes([bytes[2], bytes[3]])) + 1,
            v_active: u32::from(u16::from_le_bytes([bytes[4], bytes[5]])) + 1,
            v_refresh_hz: u16::from(bytes[6]) + 1,
            formula: options & 0x03,
            ntsc_refresh: options & 0x10 != 0,
            stereo_3d: DisplayIdStereo3d::from_bits((options >> 5) & 0x03),
            preferred: options & 0x80 != 0,
            reserved_bits: (options >> 2) & 0x03,
            reserved_byte: bytes[1],
        });
    }
    Ok(timings)
}

fn decode_type6_timings(
    block: &DisplayIdDataBlock,
) -> Result<Vec<DisplayIdType6Timing>, ExtensionError> {
    if block.payload.is_empty() {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: 0,
            minimum: 14,
            multiple: 0,
        });
    }
    let mut timings = Vec::new();
    let mut offset = 0usize;
    while offset < block.payload.len() {
        let remaining = &block.payload[offset..];
        if remaining.len() < 14 {
            return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
                tag: block.tag,
                length: block.payload.len(),
                minimum: 14,
                multiple: 0,
            });
        }
        let has_size_info = remaining[2] & 0x40 != 0;
        let entry_len = if has_size_info { 17 } else { 14 };
        if remaining.len() < entry_len {
            return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
                tag: block.tag,
                length: block.payload.len(),
                minimum: entry_len,
                multiple: 0,
            });
        }
        let bytes = &remaining[..entry_len];
        let clock = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]);
        let h_word = u16::from_le_bytes([bytes[3], bytes[4]]);
        let v_word = u16::from_le_bytes([bytes[5], bytes[6]]);
        timings.push(DisplayIdType6Timing {
            pixel_clock_khz: (clock & 0x3F_FFFF) + 1,
            h_active: u32::from(h_word & 0x7FFF) + 1,
            h_blank: (u32::from(bytes[7]) | (u32::from(bytes[9] & 0x0F) << 8)) + 1,
            h_sync_offset: (u32::from(bytes[8]) | (u32::from(bytes[9] & 0xF0) << 4)) + 1,
            h_sync_width: u32::from(bytes[10]) + 1,
            v_active: u32::from(v_word & 0x7FFF) + 1,
            v_blank: u32::from(bytes[11]) + 1,
            v_sync_offset: u32::from(bytes[12]) + 1,
            v_sync_width: u32::from(bytes[13] & 0x0F) + 1,
            h_sync_positive: h_word & 0x8000 != 0,
            v_sync_positive: v_word & 0x8000 != 0,
            interlaced: bytes[13] & 0x80 != 0,
            stereo_3d: DisplayIdStereo3d::from_bits((bytes[13] >> 5) & 0x03),
            preferred: clock & 0x80_0000 != 0,
            size_info: has_size_info.then(|| DisplayIdType6SizeInfo {
                aspect_multiplier_raw: bytes[14],
                vertical_size_stored: u16::from(bytes[15]) | (u16::from(bytes[16] & 0x0F) << 8),
                size_multiplier_minus1: bytes[16] >> 4,
            }),
        });
        offset += entry_len;
    }
    Ok(timings)
}

fn color_characteristics_used_len(payload: &[u8]) -> Option<usize> {
    let flags = *payload.first()?;
    let num_primaries = usize::from((flags >> 4) & 0x07);
    let num_whitepoints = usize::from(flags & 0x0F);
    let used = 1 + usize::from(num_primaries == 0) + 3 * (num_primaries + num_whitepoints);
    (used <= payload.len()).then_some(used)
}

fn decode_color_characteristics(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdColorCharacteristics, ExtensionError> {
    let payload = &block.payload;
    let Some(&flags) = payload.first() else {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: 0,
            minimum: 1,
            multiple: 0,
        });
    };
    let temporal_color = flags & 0x80 != 0;
    let num_primaries = usize::from((flags >> 4) & 0x07);
    let num_whitepoints = usize::from(flags & 0x0F);
    let mut offset = 1usize;
    let mut color_space = None;
    if num_primaries == 0 {
        let Some(&space) = payload.get(1) else {
            return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
                tag: block.tag,
                length: payload.len(),
                minimum: 2,
                multiple: 0,
            });
        };
        color_space = Some(DisplayIdColorSpace::from_byte(space));
        offset = 2;
    }
    let needed = offset + 3 * (num_primaries + num_whitepoints);
    if payload.len() < needed {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: payload.len(),
            minimum: needed,
            multiple: 0,
        });
    }
    let point_at = |index: usize| DisplayIdColorPoint {
        x: u16::from(payload[index]) | (u16::from(payload[index + 1] & 0x0F) << 8),
        y: u16::from(payload[index + 1] >> 4) | (u16::from(payload[index + 2]) << 4),
    };
    let mut points = Vec::with_capacity(num_primaries);
    for index in 0..num_primaries {
        points.push(point_at(offset + 3 * index));
    }
    offset += 3 * num_primaries;
    let mut white_points = Vec::with_capacity(num_whitepoints);
    for index in 0..num_whitepoints {
        white_points.push(point_at(offset + 3 * index));
    }
    Ok(DisplayIdColorCharacteristics {
        cie_1976: block.revision & 0x80 != 0,
        transfer_characteristics_id: (block.revision >> 3) & 0x0F,
        temporal_color,
        primaries: match color_space {
            Some(space) => DisplayIdColorPrimaries::ColorSpace(space),
            None => DisplayIdColorPrimaries::Coordinates(points),
        },
        white_points,
        raw: payload.clone(),
    })
}

fn decode_display_parameters(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdDisplayParameters, ExtensionError> {
    if block.payload.len() < 29 {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: 29,
            multiple: 0,
        });
    }
    let bytes = &block.payload;
    Ok(DisplayIdDisplayParameters {
        horizontal_image_size_mm: u16::from_le_bytes([bytes[0], bytes[1]]),
        vertical_image_size_mm: u16::from_le_bytes([bytes[2], bytes[3]]),
        horizontal_pixel_count: u16::from_le_bytes([bytes[4], bytes[5]]),
        vertical_pixel_count: u16::from_le_bytes([bytes[6], bytes[7]]),
        features: bytes[8],
        primary_color_1: [bytes[9], bytes[10], bytes[11]],
        primary_color_2: [bytes[12], bytes[13], bytes[14]],
        primary_color_3: [bytes[15], bytes[16], bytes[17]],
        white_point: [bytes[18], bytes[19], bytes[20]],
        max_luminance_full: u16::from_le_bytes([bytes[21], bytes[22]]),
        max_luminance_10_percent: u16::from_le_bytes([bytes[23], bytes[24]]),
        min_luminance: u16::from_le_bytes([bytes[25], bytes[26]]),
        color_depth_and_technology: bytes[27],
        gamma_eotf: bytes[28],
        raw: bytes.to_vec(),
    })
}

fn decode_display_parameters_1x(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdDisplayParameters1x, ExtensionError> {
    if block.payload.len() != 12 {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: 12,
            multiple: 0,
        });
    }
    let bytes = &block.payload;
    Ok(DisplayIdDisplayParameters1x {
        horizontal_image_size_tenth_mm: u16::from_le_bytes([bytes[0], bytes[1]]),
        vertical_image_size_tenth_mm: u16::from_le_bytes([bytes[2], bytes[3]]),
        horizontal_pixel_count: u16::from_le_bytes([bytes[4], bytes[5]]),
        vertical_pixel_count: u16::from_le_bytes([bytes[6], bytes[7]]),
        features: bytes[8],
        gamma: bytes[9],
        aspect_ratio: bytes[10],
        dynamic_bpc: bytes[11],
        raw: bytes.to_vec(),
    })
}

fn decode_dynamic_video_timing_range(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdDynamicVideoTimingRange, ExtensionError> {
    if block.payload.len() < 9 {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: 9,
            multiple: 0,
        });
    }
    let bytes = &block.payload;
    let min_pixel_clock_khz = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]) + 1;
    let max_pixel_clock_khz = u32::from_le_bytes([bytes[3], bytes[4], bytes[5], 0]) + 1;
    let min_vfreq_hz = bytes[6];
    let max_vfreq_lower = bytes[7];
    let flags = bytes[8];
    let max_vfreq_upper = (flags & 0x03) as u16;
    let max_vfreq_hz = (max_vfreq_upper << 8) | u16::from(max_vfreq_lower);
    let seamless_dynamic_video_timing = (flags & 0x80) != 0;

    if min_pixel_clock_khz > max_pixel_clock_khz {
        return Err(ExtensionError::InvalidDisplayIdDynamicRange {
            tag: block.tag,
            reason: "min pixel clock exceeds max pixel clock",
        });
    }
    if min_vfreq_hz == 0 || max_vfreq_hz == 0 || u16::from(min_vfreq_hz) > max_vfreq_hz {
        return Err(ExtensionError::InvalidDisplayIdDynamicRange {
            tag: block.tag,
            reason: "min refresh rate exceeds max refresh rate or is zero",
        });
    }

    Ok(DisplayIdDynamicVideoTimingRange {
        min_pixel_clock_khz,
        max_pixel_clock_khz,
        min_vfreq_hz,
        max_vfreq_hz,
        seamless_dynamic_video_timing,
        raw: block.payload.clone(),
    })
}

fn decode_video_timing_range_limits(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdVideoTimingRangeLimits, ExtensionError> {
    if block.payload.len() != 15 {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: 15,
            multiple: 15,
        });
    }
    let bytes = &block.payload;
    let min_pixel_clock_khz = (u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]) + 1) * 10;
    let max_pixel_clock_khz = (u32::from_le_bytes([bytes[3], bytes[4], bytes[5], 0]) + 1) * 10;
    let min_hfreq_khz = bytes[6];
    let max_hfreq_khz = bytes[7];
    let min_h_blanking = u16::from_le_bytes([bytes[8], bytes[9]]);
    let min_vfreq_hz = bytes[10];
    let max_vfreq_hz = bytes[11];
    let min_v_blanking = u16::from_le_bytes([bytes[12], bytes[13]]);
    let flags = bytes[14];

    if min_pixel_clock_khz > max_pixel_clock_khz {
        return Err(ExtensionError::InvalidDisplayIdDynamicRange {
            tag: block.tag,
            reason: "min pixel clock exceeds max pixel clock",
        });
    }
    if min_hfreq_khz > max_hfreq_khz {
        return Err(ExtensionError::InvalidDisplayIdDynamicRange {
            tag: block.tag,
            reason: "min horizontal frequency exceeds max",
        });
    }
    if min_vfreq_hz == 0 || max_vfreq_hz == 0 || min_vfreq_hz > max_vfreq_hz {
        return Err(ExtensionError::InvalidDisplayIdDynamicRange {
            tag: block.tag,
            reason: "min refresh rate exceeds max refresh rate or is zero",
        });
    }

    Ok(DisplayIdVideoTimingRangeLimits {
        min_pixel_clock_khz,
        max_pixel_clock_khz,
        min_hfreq_khz,
        max_hfreq_khz,
        min_h_blanking,
        min_vfreq_hz,
        max_vfreq_hz,
        min_v_blanking,
        supports_interlaced: flags & 0x80 != 0,
        supports_cvt: flags & 0x40 != 0,
        supports_cvt_reduced_blanking: flags & 0x20 != 0,
        discrete_frequency: flags & 0x10 != 0,
        raw: block.payload.clone(),
    })
}

fn decode_interface_features(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdInterfaceFeatures, ExtensionError> {
    if block.payload.len() < 9 {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: 9,
            multiple: 0,
        });
    }
    let bytes = &block.payload;
    if bytes[8] > 7 {
        return Err(ExtensionError::InvalidDisplayIdFeatureField {
            field: "additional_colorspace_count",
            value: bytes[8],
            maximum: 7,
        });
    }
    Ok(DisplayIdInterfaceFeatures {
        color_depth_rgb: bytes[0],
        color_depth_ycbcr444: bytes[1],
        color_depth_ycbcr422: bytes[2],
        color_depth_ycbcr420: bytes[3],
        min_ycbcr420_pixel_rate: bytes[4],
        audio_flags: bytes[5],
        colorspace_eotf_1: bytes[6],
        colorspace_eotf_2: bytes[7],
        additional_colorspace_count: bytes[8],
        raw: bytes.to_vec(),
    })
}

fn decode_product_identification(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdProductIdentification, ExtensionError> {
    if block.payload.len() < 12 {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: 12,
            multiple: 0,
        });
    }
    let bytes = &block.payload;
    let name_len = bytes[11] as usize;
    if 12 + name_len > bytes.len() {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: bytes.len(),
            minimum: 12 + name_len,
            multiple: 0,
        });
    }
    Ok(DisplayIdProductIdentification {
        vendor_id: [bytes[0], bytes[1], bytes[2]],
        vendor_id_is_oui: block.tag == 0x20,
        product_code: u16::from_le_bytes([bytes[3], bytes[4]]),
        serial_number: u32::from_le_bytes([bytes[5], bytes[6], bytes[7], bytes[8]]),
        week_of_manufacture: bytes[9],
        year: 2000 + u16::from(bytes[10]),
        product_name: bytes[12..12 + name_len].to_vec(),
        raw: bytes.to_vec(),
    })
}

fn stereo_method_parameter_error(tag: u8, code: u8) -> ExtensionError {
    ExtensionError::InvalidDisplayIdStereoInterface {
        tag,
        reason: match code {
            0..=1 | 3 | 5 => "stereo method expects one parameter byte",
            2 => "pixel-interleaved stereo method expects eight parameter bytes",
            4 => "multi-view stereo method expects two parameter bytes",
            _ => "reserved stereo method has invalid parameters",
        },
    }
}

fn decode_stereo_interface(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdStereoInterface, ExtensionError> {
    let bytes = &block.payload;
    if bytes.is_empty() {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: 0,
            minimum: 2,
            multiple: 0,
        });
    }
    let method_block_len = usize::from(bytes[0]);
    if method_block_len == 0 || 1 + method_block_len > bytes.len() {
        return Err(ExtensionError::InvalidDisplayIdStereoInterface {
            tag: block.tag,
            reason: "stereo interface method block exceeds payload",
        });
    }
    let code = bytes[1];
    let parameters = &bytes[2..1 + method_block_len];
    let method = match code {
        0 => {
            if parameters.len() != 1 {
                return Err(stereo_method_parameter_error(block.tag, code));
            }
            DisplayIdStereoMethod::FieldSequential {
                lr_polarity_0_1: parameters[0] & 0x01 != 0,
            }
        }
        1 => {
            if parameters.len() != 1 {
                return Err(stereo_method_parameter_error(block.tag, code));
            }
            DisplayIdStereoMethod::SideBySide {
                right_eye_in_left_half: parameters[0] & 0x01 != 0,
            }
        }
        2 => {
            if parameters.len() != 8 {
                return Err(stereo_method_parameter_error(block.tag, code));
            }
            let mut pattern = [0u8; 8];
            pattern.copy_from_slice(parameters);
            DisplayIdStereoMethod::PixelInterleaved { pattern }
        }
        3 => {
            if parameters.len() != 1 {
                return Err(stereo_method_parameter_error(block.tag, code));
            }
            DisplayIdStereoMethod::DualInterface {
                right_eye: parameters[0] & 0x01 != 0,
                mirroring: DisplayIdStereoMirroring::from_code(parameters[0] >> 1),
            }
        }
        4 => {
            if parameters.len() != 2 {
                return Err(stereo_method_parameter_error(block.tag, code));
            }
            DisplayIdStereoMethod::MultiView {
                views: parameters[0],
                interleaving_method: parameters[1],
            }
        }
        5 => {
            if parameters.len() != 1 {
                return Err(stereo_method_parameter_error(block.tag, code));
            }
            DisplayIdStereoMethod::StackedFrame {
                right_eye_in_top_half: parameters[0] & 0x01 != 0,
            }
        }
        0xFF => DisplayIdStereoMethod::Proprietary {
            parameters: parameters.to_vec(),
        },
        reserved => DisplayIdStereoMethod::Reserved {
            code: reserved,
            parameters: parameters.to_vec(),
        },
    };

    let timing_scope = DisplayIdStereoTimingScope::from_bits(block.revision >> 6);
    let mut timing_codes = Vec::new();
    let mut offset = 1 + method_block_len;
    if timing_scope.has_timing_codes() {
        while offset < bytes.len() {
            let header = bytes[offset];
            let count = usize::from(header & 0x1F);
            let end = offset + 1 + count;
            if end > bytes.len() {
                return Err(ExtensionError::InvalidDisplayIdStereoInterface {
                    tag: block.tag,
                    reason: "timing-code group exceeds payload",
                });
            }
            timing_codes.push(DisplayIdStereoTimingCodeGroup {
                code_type: header >> 6,
                codes: bytes[offset + 1..end].to_vec(),
            });
            offset = end;
        }
    } else if offset != bytes.len() {
        return Err(ExtensionError::InvalidDisplayIdStereoInterface {
            tag: block.tag,
            reason: "timing-code bytes require a timing scope that lists them",
        });
    }
    Ok(DisplayIdStereoInterface {
        timing_scope,
        method,
        timing_codes,
    })
}

fn decode_tiled_display_topology(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdTiledDisplayTopology, ExtensionError> {
    if block.payload.len() < 22 {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: 22,
            multiple: 0,
        });
    }
    let b = &block.payload;
    let caps = b[0];
    let num_v_stored = (b[1] & 0x0F) | ((b[3] & 0x30) >> 4);
    let num_h_stored = ((b[1] >> 4) & 0x0F) | ((b[3] & 0xC0) >> 4);
    let tile_v_location = (b[2] & 0x0F) | ((b[3] & 0x03) << 4);
    let tile_h_location = ((b[2] >> 4) & 0x0F) | ((b[3] & 0x0C) << 2);
    let tile_width = u16::from_le_bytes([b[4], b[5]]) + 1;
    let tile_height = u16::from_le_bytes([b[6], b[7]]) + 1;
    let pixel_multiplier = b[8];
    let has_bevel = caps & 0x40 != 0;
    let (bevel_top, bevel_bottom, bevel_right, bevel_left) = if has_bevel {
        (Some(b[9]), Some(b[10]), Some(b[11]), Some(b[12]))
    } else {
        (None, None, None, None)
    };
    let tiles_h = num_h_stored + 1;
    let tiles_v = num_v_stored + 1;
    if tile_h_location >= tiles_h || tile_v_location >= tiles_v {
        return Err(ExtensionError::InvalidDisplayIdDynamicRange {
            tag: block.tag,
            reason: "tile location exceeds tile count",
        });
    }
    if !has_bevel && pixel_multiplier != 0 {
        return Err(ExtensionError::InvalidDisplayIdDynamicRange {
            tag: block.tag,
            reason: "bevel multiplier set without bevel info",
        });
    }
    Ok(DisplayIdTiledDisplayTopology {
        caps,
        tiles_h,
        tiles_v,
        tile_location_h: tile_h_location,
        tile_location_v: tile_v_location,
        tile_width,
        tile_height,
        pixel_multiplier,
        bevel_top,
        bevel_bottom,
        bevel_right,
        bevel_left,
        vendor_id: [b[13], b[14], b[15]],
        vendor_id_is_oui: block.tag == 0x28,
        product_code: u16::from_le_bytes([b[16], b[17]]),
        serial_number: u32::from_le_bytes([b[18], b[19], b[20], b[21]]),
        raw: b.to_vec(),
    })
}

fn decode_formula_timings(
    block: &DisplayIdDataBlock,
) -> Result<Vec<DisplayIdFormulaTiming>, ExtensionError> {
    if block.payload.len() < 6 || !block.payload.len().is_multiple_of(6) {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: 6,
            multiple: 6,
        });
    }
    let mut timings = Vec::with_capacity(block.payload.len() / 6);
    for bytes in block.payload.as_chunks::<6>().0 {
        let options = bytes[0];
        timings.push(DisplayIdFormulaTiming {
            h_active: u16::from_le_bytes([bytes[1], bytes[2]]) + 1,
            v_active: u16::from_le_bytes([bytes[3], bytes[4]]) + 1,
            v_refresh_hz: u16::from(bytes[5]) + 1,
            formula: options & 0x07,
            ntsc_refresh: options & 0x10 != 0,
            stereo_3d: (options >> 5) & 0x03,
        });
    }
    Ok(timings)
}

fn decode_type_x_timings(
    block: &DisplayIdDataBlock,
) -> Result<Vec<DisplayIdTypeXTiming>, ExtensionError> {
    let size = 6 + usize::from((block.revision & 0x70) >> 4);
    if !(6..=8).contains(&size) {
        return Err(ExtensionError::InvalidDisplayIdTypeXDescriptorSize { size: size as u8 });
    }
    if block.payload.is_empty() || !block.payload.len().is_multiple_of(size) {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: size,
            multiple: size,
        });
    }
    let mut timings = Vec::with_capacity(block.payload.len() / size);
    for bytes in block.payload.chunks_exact(size) {
        let options = bytes[0];
        let refresh_low = u16::from(bytes[5]);
        let (v_refresh_hz, delta_h_blank, additional_v_blank, alt_min_v_blank) = if size >= 7 {
            let extension = bytes[6];
            (
                1 + refresh_low + (u16::from(extension & 0x03) << 8),
                (extension >> 2) & 0x07,
                (extension >> 5) & 0x07,
                size >= 8 && bytes[7] & 0x01 != 0,
            )
        } else {
            (1 + refresh_low, 0, 0, false)
        };
        timings.push(DisplayIdTypeXTiming {
            h_active: u32::from(u16::from_le_bytes([bytes[1], bytes[2]])) + 1,
            v_active: u32::from(u16::from_le_bytes([bytes[3], bytes[4]])) + 1,
            v_refresh_hz,
            formula: options & 0x07,
            vr_hb: options & 0x10 != 0,
            early_vsync: options & 0x08 != 0,
            ycbcr420: options & 0x80 != 0,
            stereo_3d: DisplayIdStereo3d::from_bits((options >> 5) & 0x03),
            delta_h_blank,
            additional_v_blank,
            alt_min_v_blank,
        });
    }
    Ok(timings)
}

fn decode_container_id(block: &DisplayIdDataBlock) -> Result<DisplayIdContainerId, ExtensionError> {
    if block.payload.len() != 16 {
        return Err(ExtensionError::InvalidDisplayIdContainerIdLength {
            length: block.payload.len(),
        });
    }
    let mut id = [0u8; 16];
    id.copy_from_slice(&block.payload);
    Ok(DisplayIdContainerId { id })
}

fn decode_vesa_dmt_timings(block: &DisplayIdDataBlock) -> DisplayIdVesaDmtTimings {
    let split = block.payload.len().min(10);
    DisplayIdVesaDmtTimings {
        bitmap: block.payload[..split].to_vec(),
        raw_tail: block.payload[split..].to_vec(),
    }
}

fn decode_cta_vic_timings(block: &DisplayIdDataBlock) -> DisplayIdCtaVicTimings {
    let split = block.payload.len().min(8);
    DisplayIdCtaVicTimings {
        bitmap: block.payload[..split].to_vec(),
        raw_tail: block.payload[split..].to_vec(),
    }
}

fn decode_vendor_specific(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdVendorSpecific, ExtensionError> {
    if block.payload.len() < 3 {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: 3,
            multiple: 0,
        });
    }
    let oui = [block.payload[0], block.payload[1], block.payload[2]];
    Ok(DisplayIdVendorSpecific {
        revision: block.revision,
        oui,
        payload: block.payload[3..].to_vec(),
    })
}

fn decode_display_device_data(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdDisplayDeviceData, ExtensionError> {
    if block.payload.len() != 13 {
        return Err(ExtensionError::InvalidDisplayIdDisplayDeviceLength {
            length: block.payload.len(),
        });
    }
    let bytes = &block.payload;
    let native_horizontal = u16::from_le_bytes([bytes[2], bytes[3]]);
    let native_vertical = u16::from_le_bytes([bytes[4], bytes[5]]);
    let flags = bytes[7];
    Ok(DisplayIdDisplayDeviceData {
        technology: DisplayIdDeviceTechnology::from_byte(bytes[0]),
        operating_mode: DisplayIdOperatingMode::from_nibble(bytes[1] >> 4),
        backlight_switchable: bytes[1] & 0x08 != 0,
        backlight_controllable: bytes[1] & 0x04 != 0,
        native_horizontal_pixels: if native_horizontal == 0 {
            0
        } else {
            u32::from(native_horizontal) + 1
        },
        native_vertical_pixels: if native_vertical == 0 {
            0
        } else {
            u32::from(native_vertical) + 1
        },
        aspect_ratio_x100: 100 + u16::from(bytes[6]),
        default_orientation: DisplayIdDefaultOrientation::from_bits(flags >> 6),
        rotation_capability: DisplayIdRotationCapability::from_bits((flags >> 4) & 0x03),
        zero_pixel_location: DisplayIdZeroPixelLocation::from_bits((flags >> 2) & 0x03),
        scan_direction: DisplayIdScanDirection::from_bits(flags & 0x03),
        subpixel_layout: DisplayIdSubpixelLayout::from_byte(bytes[8]),
        horizontal_pitch_hundredths_mm: bytes[9],
        vertical_pitch_hundredths_mm: bytes[10],
        color_bit_depth: bytes[11] & 0x0F,
        response_time_ms: bytes[12] & 0x7F,
        response_time_white_to_black: bytes[12] & 0x80 != 0,
    })
}

fn decode_brightness_luminance_range(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdBrightnessLuminanceRange, ExtensionError> {
    if block.payload.len() != 6 {
        return Err(ExtensionError::InvalidDisplayIdBrightnessLuminanceLength {
            length: block.payload.len(),
        });
    }
    let bytes = &block.payload;
    Ok(DisplayIdBrightnessLuminanceRange {
        minimum_sdr_luminance: u16::from_le_bytes([bytes[0], bytes[1]]),
        maximum_suggested_sdr_luminance: u16::from_le_bytes([bytes[2], bytes[3]]),
        maximum_boost_sdr_luminance: u16::from_le_bytes([bytes[4], bytes[5]]),
    })
}

fn decode_interface_power_sequencing(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdInterfacePowerSequencing, ExtensionError> {
    if block.payload.len() != 6 {
        return Err(ExtensionError::InvalidDisplayIdPowerSequencingLength {
            length: block.payload.len(),
        });
    }
    let bytes = &block.payload;
    Ok(DisplayIdInterfacePowerSequencing {
        t1_min_tenths_ms: bytes[0] >> 4,
        t1_max_units_2ms: bytes[0] & 0x0F,
        t2_max_units_2ms: bytes[1] & 0x3F,
        t3_max_units_2ms: bytes[2] & 0x3F,
        t4_min_units_10ms: bytes[3] & 0x7F,
        t5_min_units_10ms: bytes[4] & 0x3F,
        t6_min_units_10ms: bytes[5] & 0x3F,
    })
}

fn decode_transfer_characteristics(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdTransferCharacteristics, ExtensionError> {
    if block.payload.is_empty() {
        return Err(
            ExtensionError::InvalidDisplayIdTransferCharacteristicsLength {
                length: block.payload.len(),
            },
        );
    }
    let bytes = &block.payload;
    let flags = bytes[0];
    let four_parameter_curves = flags & 0x20 != 0;
    let mut curves = Vec::new();
    let mut offset = 1usize;
    while offset < bytes.len() {
        let count_offset = offset;
        let samples = usize::from(bytes[offset]);
        if samples == 0 {
            return Err(ExtensionError::InvalidDisplayIdTransferCurve {
                offset: count_offset,
                reason: "sample count is zero",
            });
        }
        if four_parameter_curves {
            if samples != 5 {
                return Err(ExtensionError::InvalidDisplayIdTransferCurve {
                    offset: count_offset,
                    reason: "four-parameter curve requires 5 samples",
                });
            }
            if offset + 6 > bytes.len() {
                return Err(ExtensionError::InvalidDisplayIdTransferCurve {
                    offset: count_offset,
                    reason: "curve exceeds payload",
                });
            }
            curves.push(DisplayIdTransferCurve::FourParameter {
                a0: bytes[offset + 1],
                a1: bytes[offset + 2],
                a2: bytes[offset + 3],
                a3: bytes[offset + 4],
                gamma_x100: 100 + u16::from(bytes[offset + 5]),
            });
            offset += 6;
        } else {
            let end = offset + samples;
            if end > bytes.len() {
                return Err(ExtensionError::InvalidDisplayIdTransferCurve {
                    offset: count_offset,
                    reason: "curve exceeds payload",
                });
            }
            curves.push(DisplayIdTransferCurve::Sampled {
                deltas: bytes[offset + 1..end].to_vec(),
            });
            offset = end;
        }
    }
    Ok(DisplayIdTransferCharacteristics {
        identifier: block.revision >> 4,
        first_curve_is_white: flags & 0x80 != 0,
        individual_response_curves: flags & 0x40 != 0,
        four_parameter_curves,
        curves,
    })
}

fn decode_display_interface(
    block: &DisplayIdDataBlock,
) -> Result<DisplayIdDisplayInterface, ExtensionError> {
    if block.payload.len() != 10 {
        return Err(ExtensionError::InvalidDisplayIdDisplayInterfaceLength {
            length: block.payload.len(),
        });
    }
    let bytes = &block.payload;
    let (interface_type, low) = DisplayIdInterfaceType::decode(bytes[0]);
    let link_count = match interface_type {
        DisplayIdInterfaceType::Analog(_) => 0,
        _ => low,
    };
    Ok(DisplayIdDisplayInterface {
        interface_type,
        link_count,
        standard_version_major: bytes[1] >> 4,
        standard_version_minor: bytes[1] & 0x0F,
        rgb_bit_depths: bytes[2],
        ycbcr444_bit_depths: bytes[3],
        ycbcr422_bit_depths: bytes[4],
        content_protection: DisplayIdContentProtection::from_nibble(bytes[5] & 0x0F),
        content_protection_version_major: bytes[6] >> 4,
        content_protection_version_minor: bytes[6] & 0x0F,
        spread_spectrum: DisplayIdSpreadSpectrum::from_bits(bytes[7] >> 6),
        spread_spectrum_tenths_percent: bytes[7] & 0x0F,
        raw: bytes.clone(),
    })
}

fn decode_adaptive_sync(
    block: &DisplayIdDataBlock,
) -> Result<Vec<DisplayIdAdaptiveSyncDescriptor>, ExtensionError> {
    let size = 6 + usize::from((block.revision & 0x70) >> 4);
    if block.payload.is_empty() || !block.payload.len().is_multiple_of(size) {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: block.payload.len(),
            minimum: size,
            multiple: size,
        });
    }
    let mut descriptors = Vec::with_capacity(block.payload.len() / size);
    for bytes in block.payload.chunks_exact(size) {
        let flags = bytes[0];
        let min_refresh_hz = bytes[2];
        let max_refresh_hz = 1 + u16::from(bytes[3]) + (u16::from(bytes[4] & 0x03) << 8);
        if min_refresh_hz == 0 || u16::from(min_refresh_hz) > max_refresh_hz {
            return Err(ExtensionError::InvalidDisplayIdAdaptiveSyncRange {
                min_refresh_hz,
                max_refresh_hz,
            });
        }
        descriptors.push(DisplayIdAdaptiveSyncDescriptor {
            native_panel_range: flags & 0x01 != 0,
            average_v_total_mode: (flags >> 2) & 0x03,
            seamless_transition_supported: flags & 0x10 == 0,
            increase_without_jitter_impact: flags & 0x02 != 0,
            decrease_without_jitter_impact: flags & 0x20 != 0,
            max_duration_increase_units: bytes[1],
            min_refresh_hz,
            max_refresh_hz,
            max_duration_decrease_units: bytes[5],
            reserved: bytes[6..].to_vec(),
        });
    }
    Ok(descriptors)
}

fn decode_enumerated_timing_codes(block: &DisplayIdDataBlock) -> Result<Vec<u16>, ExtensionError> {
    let two_byte = block.revision & 0x08 != 0;
    let bytes = &block.payload;
    if bytes.is_empty() {
        return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
            tag: block.tag,
            length: 0,
            minimum: 1,
            multiple: 0,
        });
    }
    if two_byte {
        if !bytes.len().is_multiple_of(2) {
            return Err(ExtensionError::InvalidDisplayIdDataBlockLength {
                tag: block.tag,
                length: bytes.len(),
                minimum: 2,
                multiple: 2,
            });
        }
        Ok(bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect())
    } else {
        Ok(bytes.iter().map(|&b| u16::from(b)).collect())
    }
}

/// Errors returned while reading an extension's structured view.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExtensionError {
    /// The block is not a CTA-861 extension.
    NotCta861,
    /// The block is not a DisplayID extension.
    NotDisplayId,
    /// The DisplayID payload cannot fit inside one EDID extension block.
    InvalidDisplayIdLength {
        /// Declared number of data-block bytes.
        length: usize,
        /// Maximum representable number of data-block bytes.
        maximum: usize,
    },
    /// The DisplayID section checksum is invalid.
    InvalidDisplayIdChecksum {
        /// Section byte sum modulo 256.
        sum: u8,
    },
    /// A DisplayID data-block declaration exceeds the bounded section.
    TruncatedDisplayIdDataBlock {
        /// Offset of the data-block header within the EDID block.
        offset: usize,
        /// DisplayID data-block tag.
        tag: u8,
        /// Declared payload length.
        length: usize,
        /// Payload bytes available before the section checksum.
        available: usize,
    },
    /// A known DisplayID data block has an unsupported payload shape.
    InvalidDisplayIdDataBlockLength {
        /// DisplayID data-block tag.
        tag: u8,
        /// Actual payload length.
        length: usize,
        /// Minimum payload length for the typed view.
        minimum: usize,
        /// Required entry multiple, or zero when no multiple applies.
        multiple: usize,
    },
    /// A DisplayID section ends with fewer than three bytes for a block header.
    TruncatedDisplayIdDataBlockHeader {
        /// Offset where the incomplete header starts.
        offset: usize,
        /// Header bytes available before the section checksum.
        available: usize,
    },
    /// A DisplayID Type X block declares an unsupported descriptor size.
    InvalidDisplayIdTypeXDescriptorSize {
        /// Descriptor size in bytes derived from the block revision.
        size: u8,
    },
    /// A DisplayID ContainerID payload is not exactly 16 bytes.
    InvalidDisplayIdContainerIdLength {
        /// Actual payload length.
        length: usize,
    },
    /// A DisplayID Display Device Data Block payload is not exactly 13 bytes.
    InvalidDisplayIdDisplayDeviceLength {
        /// Actual payload length.
        length: usize,
    },
    /// A DisplayID Interface Power Sequencing payload is not exactly 6 bytes.
    InvalidDisplayIdPowerSequencingLength {
        /// Actual payload length.
        length: usize,
    },
    /// A DisplayID Transfer Characteristics payload is empty.
    InvalidDisplayIdTransferCharacteristicsLength {
        /// Actual payload length.
        length: usize,
    },
    /// A DisplayID Transfer Characteristics curve is malformed.
    InvalidDisplayIdTransferCurve {
        /// Byte offset of the curve's sample-count byte within the payload.
        offset: usize,
        /// Description of the invalid layout.
        reason: &'static str,
    },
    /// A DisplayID Stereo Display Interface block is malformed.
    InvalidDisplayIdStereoInterface {
        /// DisplayID data-block tag.
        tag: u8,
        /// Description of the invalid layout.
        reason: &'static str,
    },
    /// A DisplayID Display Interface payload is not exactly 10 bytes.
    InvalidDisplayIdDisplayInterfaceLength {
        /// Actual payload length.
        length: usize,
    },
    /// A DisplayID Brightness Luminance Range payload is not exactly 6 bytes.
    InvalidDisplayIdBrightnessLuminanceLength {
        /// Actual payload length.
        length: usize,
    },
    /// A DisplayID Adaptive Sync refresh-rate range is invalid (zero or min > max).
    InvalidDisplayIdAdaptiveSyncRange {
        /// Minimum refresh rate in Hz.
        min_refresh_hz: u8,
        /// Maximum refresh rate in Hz.
        max_refresh_hz: u16,
    },
    /// A CTA data-block header declares bytes beyond the data-block collection.
    TruncatedDataBlock {
        /// Offset of the data-block header within the extension.
        offset: usize,
        /// Declared payload length.
        length: usize,
    },
    /// CTA's DTD offset is outside the block.
    InvalidDtdOffset {
        /// Raw CTA DTD offset byte.
        offset: usize,
    },
    /// CTA data block payload has an invalid audio length.
    InvalidAudioDataBlockLength {
        /// Actual payload length.
        length: usize,
    },
    /// CTA video data block has no SVD entries.
    InvalidVideoDataBlockLength {
        /// Actual payload length.
        length: usize,
    },
    /// CTA video data block contains a zero VIC.
    InvalidVideoCode {
        /// Zero-based payload index.
        index: usize,
    },
    /// CTA extended data block payload is shorter than its known minimum.
    TruncatedExtendedDataBlock {
        /// Extended tag code.
        extended_tag: u8,
        /// Actual payload length including the extended tag.
        length: usize,
        /// Minimum payload length including the extended tag.
        minimum: usize,
    },
    /// A CTA InfoFrame Data Block entry has an invalid layout.
    InvalidCtaInfoFrameEntry {
        /// Byte offset of the entry within the extended payload.
        offset: usize,
        /// Description of the invalid layout.
        reason: &'static str,
    },
    /// A CTA DisplayID VTDB payload does not match its descriptor layout.
    InvalidCtaVtdbLength {
        /// CTA extended tag (`0x22` or `0x2A`).
        extended_tag: u8,
        /// Actual payload length including the extended tag.
        length: usize,
        /// Description of the invalid layout.
        reason: &'static str,
    },
    /// An HDMI Forum Source-Based Tone Mapping Data Block layout is invalid.
    InvalidCtaSbtmLayout {
        /// Description of the invalid layout.
        reason: &'static str,
    },
    /// CTA vendor-specific data block payload is shorter than 3-byte OUI.
    TruncatedVendorSpecificDataBlock {
        /// Actual payload length.
        length: usize,
    },
    /// CTA speaker allocation data block has an invalid length.
    InvalidSpeakerAllocationDataBlockLength {
        /// Actual payload length.
        length: usize,
    },
    /// A CTA YCbCr 4:2:0 Capability Map references an SVD index that does not exist in the collection.
    Y420CapabilityMapIndexOutOfRange {
        /// SVD index indicated by the capability map (zero-based).
        index: usize,
        /// Total number of SVD entries available in regular Video Data Blocks.
        available_svds: usize,
    },
    /// A CTA YCbCr 4:2:0 Capability Map is present but no Video Data Block exists.
    Y420CapabilityMapMissingVideoDataBlock,
    /// CTA Adaptive-Sync block has an invalid refresh rate range.
    InvalidRefreshRateRange {
        /// Minimum refresh rate in Hz.
        min_refresh_hz: u8,
        /// Maximum refresh rate in Hz.
        max_refresh_hz: u8,
    },
    /// DisplayID Dynamic Video Timing Range block has an invalid range (min > max or out of range).
    InvalidDisplayIdDynamicRange {
        /// DisplayID data-block tag.
        tag: u8,
        /// Detail description of the invalid range constraint.
        reason: &'static str,
    },
    /// A DisplayID interface feature field is out of its representable range.
    InvalidDisplayIdFeatureField {
        /// Field name.
        field: &'static str,
        /// Supplied value.
        value: u8,
        /// Maximum representable value.
        maximum: u8,
    },
    /// A DisplayID product-identification field is out of its representable range.
    InvalidDisplayIdProductField {
        /// Field name.
        field: &'static str,
        /// Supplied value.
        value: u32,
        /// Maximum representable value.
        maximum: u32,
    },
    /// A CTA HDR dynamic metadata entry has an invalid length (type_len < 2).
    InvalidDynamicHdrMetadataLength {
        /// Zero-based entry index.
        index: usize,
        /// Declared entry length byte.
        length: usize,
    },
    /// A CTA HDR dynamic metadata entry is truncated relative to the block payload.
    TruncatedDynamicHdrMetadataEntry {
        /// Zero-based entry index.
        index: usize,
        /// Available bytes.
        length: usize,
        /// Minimum required bytes.
        minimum: usize,
    },
}

impl std::fmt::Display for ExtensionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotCta861 => f.write_str("EDID block is not a CTA-861 extension"),
            Self::NotDisplayId => f.write_str("EDID block is not a DisplayID extension"),
            Self::InvalidDisplayIdLength { length, maximum } => write!(
                f,
                "DisplayID data-block length {length} exceeds maximum {maximum}"
            ),
            Self::InvalidDisplayIdChecksum { sum } => {
                write!(f, "invalid DisplayID section checksum: byte sum is {sum}")
            }
            Self::TruncatedDisplayIdDataBlock {
                offset,
                tag,
                length,
                available,
            } => write!(
                f,
                "DisplayID data block tag 0x{tag:02X} at offset {offset} declares {length} bytes, only {available} available"
            ),
            Self::InvalidDisplayIdDataBlockLength {
                tag,
                length,
                minimum,
                multiple,
            } => write!(
                f,
                "DisplayID data block tag 0x{tag:02X} has length {length}, minimum {minimum}, multiple {multiple}"
            ),
            Self::TruncatedDisplayIdDataBlockHeader { offset, available } => write!(
                f,
                "DisplayID data-block header at offset {offset} has only {available} bytes"
            ),
            Self::InvalidDisplayIdTypeXDescriptorSize { size } => write!(
                f,
                "DisplayID Type X descriptor size {size} is outside 6..=8 bytes"
            ),
            Self::InvalidDisplayIdContainerIdLength { length } => write!(
                f,
                "DisplayID ContainerID payload length {length} is not 16 bytes"
            ),
            Self::InvalidDisplayIdDisplayDeviceLength { length } => write!(
                f,
                "DisplayID Display Device payload length {length} is not 13 bytes"
            ),
            Self::InvalidDisplayIdPowerSequencingLength { length } => write!(
                f,
                "DisplayID power sequencing payload length {length} is not 6 bytes"
            ),
            Self::InvalidDisplayIdTransferCharacteristicsLength { length } => write!(
                f,
                "DisplayID transfer characteristics payload length {length} is empty"
            ),
            Self::InvalidDisplayIdTransferCurve { offset, reason } => write!(
                f,
                "DisplayID transfer curve at offset {offset} is invalid: {reason}"
            ),
            Self::InvalidDisplayIdStereoInterface { tag, reason } => write!(
                f,
                "DisplayID stereo interface block tag 0x{tag:02X} is invalid: {reason}"
            ),
            Self::InvalidDisplayIdDisplayInterfaceLength { length } => write!(
                f,
                "DisplayID Display Interface payload length {length} is not 10 bytes"
            ),
            Self::InvalidDisplayIdBrightnessLuminanceLength { length } => write!(
                f,
                "DisplayID Brightness Luminance Range payload length {length} is not 6 bytes"
            ),
            Self::InvalidDisplayIdAdaptiveSyncRange {
                min_refresh_hz,
                max_refresh_hz,
            } => write!(
                f,
                "invalid DisplayID Adaptive Sync range: {min_refresh_hz} Hz .. {max_refresh_hz} Hz"
            ),
            Self::InvalidDisplayIdDynamicRange { tag, reason } => write!(
                f,
                "DisplayID dynamic range data block 0x{tag:02X} has invalid range: {reason}"
            ),
            Self::InvalidDisplayIdFeatureField {
                field,
                value,
                maximum,
            } => write!(
                f,
                "DisplayID interface feature field {field} value {value} exceeds maximum {maximum}"
            ),
            Self::InvalidDisplayIdProductField {
                field,
                value,
                maximum,
            } => write!(
                f,
                "DisplayID product-identification field {field} value {value} exceeds maximum {maximum}"
            ),
            Self::InvalidDynamicHdrMetadataLength { index, length } => write!(
                f,
                "CTA HDR dynamic metadata entry {index} has invalid length {length}"
            ),
            Self::TruncatedDynamicHdrMetadataEntry {
                index,
                length,
                minimum,
            } => write!(
                f,
                "CTA HDR dynamic metadata entry {index} needs {minimum} bytes but only {length} available"
            ),
            Self::TruncatedDataBlock { offset, length } => write!(
                f,
                "CTA data block at offset {offset} declares {length} bytes beyond the collection"
            ),
            Self::InvalidDtdOffset { offset } => {
                write!(f, "CTA DTD offset {offset} is outside the extension")
            }
            Self::InvalidAudioDataBlockLength { length } => {
                write!(
                    f,
                    "CTA audio data block has invalid payload length {length}"
                )
            }
            Self::InvalidVideoDataBlockLength { length } => {
                write!(
                    f,
                    "CTA video data block has invalid payload length {length}"
                )
            }
            Self::InvalidVideoCode { index } => {
                write!(
                    f,
                    "CTA video data block has zero VIC at payload index {index}"
                )
            }
            Self::TruncatedExtendedDataBlock {
                extended_tag,
                length,
                minimum,
            } => write!(
                f,
                "CTA extended data block tag 0x{extended_tag:02X} has length {length}, minimum is {minimum}"
            ),
            Self::InvalidCtaInfoFrameEntry { offset, reason } => write!(
                f,
                "CTA InfoFrame data block entry at offset {offset} is invalid: {reason}"
            ),
            Self::InvalidCtaVtdbLength {
                extended_tag,
                length,
                reason,
            } => write!(
                f,
                "CTA extended tag 0x{extended_tag:02X} VTDB length {length} is invalid: {reason}"
            ),
            Self::InvalidCtaSbtmLayout { reason } => write!(
                f,
                "CTA HDMI Forum Source-Based Tone Mapping block is invalid: {reason}"
            ),
            Self::TruncatedVendorSpecificDataBlock { length } => write!(
                f,
                "CTA vendor-specific data block has payload length {length}, minimum is 3 (OUI)"
            ),
            Self::InvalidSpeakerAllocationDataBlockLength { length } => write!(
                f,
                "CTA speaker allocation data block has invalid payload length {length}"
            ),
            Self::Y420CapabilityMapIndexOutOfRange {
                index,
                available_svds,
            } => write!(
                f,
                "CTA Y420 capability map references SVD index {index} but only {available_svds} are available"
            ),
            Self::Y420CapabilityMapMissingVideoDataBlock => {
                f.write_str("CTA Y420 capability map is present without any Video Data Block")
            }
            Self::InvalidRefreshRateRange {
                min_refresh_hz,
                max_refresh_hz,
            } => write!(
                f,
                "invalid refresh rate range: {min_refresh_hz} Hz .. {max_refresh_hz} Hz"
            ),
        }
    }
}

impl std::error::Error for ExtensionError {}

fn map_cta_extension_write_error(error: ExtensionError) -> ExtensionWriteError {
    match error {
        ExtensionError::NotCta861 => ExtensionWriteError::NotCta861,
        ExtensionError::InvalidDtdOffset { offset } => {
            ExtensionWriteError::InvalidDtdOffset { offset }
        }
        source => ExtensionWriteError::InvalidCtaLayout { source },
    }
}

impl EdidBlock {
    /// Identify this block as CTA-861, DisplayID or unknown.
    #[must_use]
    pub fn extension_kind(&self) -> ExtensionKind {
        match self.raw[0] {
            0x02 => ExtensionKind::Cta861 {
                revision: self.raw[1],
            },
            0x70 => ExtensionKind::DisplayId {
                version: self.raw[1],
            },
            tag => ExtensionKind::Unknown { tag },
        }
    }
    /// Construct a CTA-861 extension containing data blocks and DTDs.
    pub fn from_cta_data_blocks_and_timings(
        revision: u8,
        blocks: &[CtaDataBlock],
        timings: &[crate::timing::DetailedTiming],
    ) -> Result<Self, ExtensionWriteError> {
        const DATA_BLOCK_OFFSET: usize = 4;
        const DTD_SIZE: usize = 18;
        const MAX_COLLECTION_LENGTH: usize = 123;

        let mut total_collection_length = 0usize;
        for block in blocks {
            if block.tag > 0x07 {
                return Err(ExtensionWriteError::InvalidCtaTag { tag: block.tag });
            }
            if block.payload.len() > 0x1F {
                return Err(ExtensionWriteError::CtaPayloadTooLong {
                    length: block.payload.len(),
                    maximum: 0x1F,
                });
            }
            total_collection_length =
                total_collection_length.saturating_add(1 + block.payload.len());
        }

        if total_collection_length > MAX_COLLECTION_LENGTH {
            return Err(ExtensionWriteError::CtaDataBlocksTooLong {
                length: total_collection_length,
                maximum: MAX_COLLECTION_LENGTH,
            });
        }

        let dtd_offset = DATA_BLOCK_OFFSET + total_collection_length;
        let maximum = (127usize.saturating_sub(dtd_offset)) / DTD_SIZE;
        if timings.len() > maximum {
            return Err(ExtensionWriteError::CtaDtdsTooLong {
                count: timings.len(),
                maximum,
            });
        }

        let mut collection = Vec::with_capacity(total_collection_length);
        for data_block in blocks {
            collection.extend_from_slice(&data_block.encode()?);
        }

        let mut block = Self {
            raw: [0; crate::edid::EDID_BLOCK_SIZE],
        };
        block.raw[0] = 0x02;
        block.raw[1] = revision;
        block.raw[2] = dtd_offset as u8;
        block.raw[3] = timings.len() as u8;
        block.raw[DATA_BLOCK_OFFSET..dtd_offset].copy_from_slice(&collection);

        for (index, timing) in timings.iter().enumerate() {
            let mut encoded = crate::edid::EdidBlock::new_default();
            encoded
                .write_detailed_checked(0, timing)
                .map_err(|source| ExtensionWriteError::CtaDtdInvalid { index, source })?;
            let start = dtd_offset + index * DTD_SIZE;
            block.raw[start..start + DTD_SIZE].copy_from_slice(&encoded.raw[54..54 + DTD_SIZE]);
        }
        block.update_checksum();
        Ok(block)
    }
    /// Replace the CTA data-block collection and clear existing CTA DTDs.
    ///
    /// The revision is preserved; all derived offsets, padding, native count,
    /// and checksum are regenerated by the checked constructor.
    pub fn replace_cta_data_blocks(
        &mut self,
        blocks: &[CtaDataBlock],
    ) -> Result<(), ExtensionWriteError> {
        if self.raw[0] != 0x02 {
            return Err(ExtensionWriteError::NotCta861);
        }
        let old_flags = self.raw[3] & 0xF0;
        let mut rebuilt = Self::from_cta_data_blocks(self.raw[1], blocks)?;
        rebuilt.raw[3] = old_flags;
        rebuilt.update_checksum();
        *self = rebuilt;
        Ok(())
    }

    /// Construct a DisplayID extension containing raw data blocks.
    pub fn from_display_id_data_blocks(
        revision: u8,
        product_type_or_primary_use: u8,
        extension_count: u8,
        blocks: &[DisplayIdDataBlock],
    ) -> Result<Self, ExtensionWriteError> {
        const DATA_OFFSET: usize = 5;

        let mut total_len = 0usize;
        for block in blocks {
            if block.payload.len() > u8::MAX as usize {
                return Err(ExtensionWriteError::DisplayIdPayloadTooLong {
                    length: block.payload.len(),
                    maximum: u8::MAX as usize,
                });
            }
            total_len = total_len.saturating_add(3 + block.payload.len());
        }
        check_display_id_payload_length(total_len)?;

        let mut payload = Vec::with_capacity(total_len);
        for data_block in blocks {
            payload.extend_from_slice(&data_block.encode()?);
        }

        let mut block = Self {
            raw: [0; crate::edid::EDID_BLOCK_SIZE],
        };
        block.raw[0] = 0x70;
        block.raw[1] = revision;
        block.raw[2] = payload.len() as u8;
        block.raw[3] = product_type_or_primary_use;
        block.raw[4] = extension_count;
        block.raw[DATA_OFFSET..DATA_OFFSET + payload.len()].copy_from_slice(&payload);
        let section_checksum = DATA_OFFSET + payload.len();
        let sum = block.raw[1..section_checksum]
            .iter()
            .fold(0u8, |sum, &byte| sum.wrapping_add(byte));
        block.raw[section_checksum] = 0u8.wrapping_sub(sum);
        block.update_checksum();
        Ok(block)
    }
    /// Replace DisplayID data blocks while preserving section header fields.
    pub fn replace_display_id_data_blocks(
        &mut self,
        blocks: &[DisplayIdDataBlock],
    ) -> Result<(), ExtensionWriteError> {
        if self.raw[0] != 0x70 {
            return Err(ExtensionWriteError::NotDisplayId);
        }
        let rebuilt =
            Self::from_display_id_data_blocks(self.raw[1], self.raw[3], self.raw[4], blocks)?;
        *self = rebuilt;
        Ok(())
    }

    /// Re-order DisplayID data blocks according to the ordering policy.
    ///
    /// `PreserveSourceOrder` is a no-op that keeps the block bytes unchanged;
    /// `Canonical` deterministically sorts the data blocks and is idempotent.
    pub fn reorder_display_id_data_blocks(
        &mut self,
        ordering: DisplayIdOrdering,
    ) -> Result<(), ExtensionWriteError> {
        if matches!(ordering, DisplayIdOrdering::PreserveSourceOrder) {
            return Ok(());
        }
        let mut blocks = self
            .display_id_data_blocks()
            .map_err(|source| ExtensionWriteError::InvalidDisplayIdLayout { source })?;
        blocks
            .sort_by(|a, b| (a.tag, a.revision, &a.payload).cmp(&(b.tag, b.revision, &b.payload)));
        self.replace_display_id_data_blocks(&blocks)
    }

    /// Construct a CTA-861 extension containing only a data-block collection.
    pub fn from_cta_data_blocks(
        revision: u8,
        blocks: &[CtaDataBlock],
    ) -> Result<Self, ExtensionWriteError> {
        Self::from_cta_data_blocks_and_timings(revision, blocks, &[])
    }

    /// Read and validate the DisplayID base-section header.
    pub fn display_id_header(&self) -> Result<DisplayIdHeader, ExtensionError> {
        if self.raw[0] != 0x70 {
            return Err(ExtensionError::NotDisplayId);
        }
        let payload_length = self.raw[2] as usize;
        const DISPLAY_ID_DATA_OFFSET: usize = 5;
        if payload_length > MAX_DISPLAY_ID_PAYLOAD {
            return Err(ExtensionError::InvalidDisplayIdLength {
                length: payload_length,
                maximum: MAX_DISPLAY_ID_PAYLOAD,
            });
        }
        let checksum_offset = DISPLAY_ID_DATA_OFFSET + payload_length;
        let sum = self.raw[1..=checksum_offset]
            .iter()
            .fold(0u8, |sum, &byte| sum.wrapping_add(byte));
        if sum != 0 {
            return Err(ExtensionError::InvalidDisplayIdChecksum { sum });
        }
        Ok(DisplayIdHeader {
            revision: self.raw[1],
            payload_length,
            product_type_or_primary_use: self.raw[3],
            extension_count: self.raw[4],
        })
    }

    /// Read bounded DisplayID data blocks without modifying the block.
    pub fn display_id_data_blocks(&self) -> Result<Vec<DisplayIdDataBlock>, ExtensionError> {
        let header = self.display_id_header()?;
        parse_display_id_data_blocks(&self.raw[5..5 + header.payload_length], 5)
    }

    /// Read all Dynamic Video Timing Range Limits from DisplayID extension blocks.
    pub fn display_id_dynamic_video_timing_ranges(
        &self,
    ) -> Result<Vec<DisplayIdDynamicVideoTimingRange>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut ranges = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x25) {
                continue;
            }
            if let DisplayIdDataBlockView::DynamicVideoTimingRange { range } = block.view()? {
                ranges.push(range);
            }
        }
        Ok(ranges)
    }

    /// Read all 1.x Video Timing Range Limits from DisplayID extension blocks.
    pub fn display_id_video_timing_range_limits(
        &self,
    ) -> Result<Vec<DisplayIdVideoTimingRangeLimits>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut ranges = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x09) {
                continue;
            }
            if let DisplayIdDataBlockView::VideoTimingRange1x { range } = block.view()? {
                ranges.push(range);
            }
        }
        Ok(ranges)
    }

    /// Read all Display Interface Features from DisplayID extension blocks.
    pub fn display_id_interface_features(
        &self,
    ) -> Result<Vec<DisplayIdInterfaceFeatures>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut features = Vec::new();
        for block in blocks {
            if block.tag != 0x26 {
                continue;
            }
            if let DisplayIdDataBlockView::InterfaceFeatures { features: f } = block.view()? {
                features.push(f);
            }
        }
        Ok(features)
    }

    /// Read all 1.x Display Interface Data Blocks (Tag `0x0F`).
    pub fn display_id_display_interfaces(
        &self,
    ) -> Result<Vec<DisplayIdDisplayInterface>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut interfaces = Vec::new();
        for block in blocks {
            if block.tag != 0x0F {
                continue;
            }
            if let DisplayIdDataBlockView::DisplayInterface { interface } = block.view()? {
                interfaces.push(interface);
            }
        }
        Ok(interfaces)
    }

    /// Read all Product Identification blocks from DisplayID extension blocks.
    pub fn display_id_product_identifications(
        &self,
    ) -> Result<Vec<DisplayIdProductIdentification>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut products = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x00 | 0x20) {
                continue;
            }
            if let DisplayIdDataBlockView::ProductIdentification { product } = block.view()? {
                products.push(product);
            }
        }
        Ok(products)
    }

    /// Read all Color Characteristics Data Blocks (Tag `0x02`).
    pub fn display_id_color_characteristics(
        &self,
    ) -> Result<Vec<DisplayIdColorCharacteristics>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut characteristics = Vec::new();
        for block in blocks {
            if block.tag != 0x02 {
                continue;
            }
            if let DisplayIdDataBlockView::ColorCharacteristics {
                characteristics: item,
            } = block.view()?
            {
                characteristics.push(item);
            }
        }
        Ok(characteristics)
    }

    /// Read all 1.x Product Serial Number Data Blocks (Tag `0x0A`).
    pub fn display_id_product_serial_numbers(
        &self,
    ) -> Result<Vec<DisplayIdStringBlock>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut serials = Vec::new();
        for block in blocks {
            if block.tag != 0x0A {
                continue;
            }
            if let DisplayIdDataBlockView::ProductSerialNumber { serial } = block.view()? {
                serials.push(serial);
            }
        }
        Ok(serials)
    }

    /// Read all 1.x General Purpose ASCII String Data Blocks (Tag `0x0B`).
    pub fn display_id_general_purpose_strings(
        &self,
    ) -> Result<Vec<DisplayIdStringBlock>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut strings = Vec::new();
        for block in blocks {
            if block.tag != 0x0B {
                continue;
            }
            if let DisplayIdDataBlockView::GeneralPurposeAsciiString { text } = block.view()? {
                strings.push(text);
            }
        }
        Ok(strings)
    }

    /// Read all Stereo Display Interface Data Blocks (Tag `0x10` or `0x27`).
    pub fn display_id_stereo_interfaces(
        &self,
    ) -> Result<Vec<DisplayIdStereoInterface>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut interfaces = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x10 | 0x27) {
                continue;
            }
            if let DisplayIdDataBlockView::StereoInterface { interface } = block.view()? {
                interfaces.push(interface);
            }
        }
        Ok(interfaces)
    }

    /// Read all Tiled Display Topology blocks from DisplayID extension blocks.
    pub fn display_id_tiled_topologies(
        &self,
    ) -> Result<Vec<DisplayIdTiledDisplayTopology>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut topologies = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x12 | 0x28) {
                continue;
            }
            if let DisplayIdDataBlockView::TiledDisplayTopology { topology } = block.view()? {
                topologies.push(topology);
            }
        }
        Ok(topologies)
    }

    /// Read all Type IX formula-based timings from DisplayID extension blocks.
    pub fn display_id_formula_timings(
        &self,
    ) -> Result<Vec<DisplayIdFormulaTiming>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut timings = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x24) {
                continue;
            }
            if let DisplayIdDataBlockView::FormulaTiming { timings: t } = block.view()? {
                timings.extend(t);
            }
        }
        Ok(timings)
    }

    /// Read all Type IV/VIII enumerated timing codes from DisplayID extension blocks.
    pub fn display_id_enumerated_timings(
        &self,
    ) -> Result<Vec<DisplayIdEnumeratedTiming>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut timings = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x06 | 0x23) {
                continue;
            }
            if let DisplayIdDataBlockView::EnumeratedTiming {
                code_type, codes, ..
            } = block.view()?
            {
                timings.extend(
                    codes
                        .into_iter()
                        .map(|code| DisplayIdEnumeratedTiming { code_type, code }),
                );
            }
        }
        Ok(timings)
    }

    /// Read all VESA DMT presence bitmaps from DisplayID extension blocks.
    pub fn display_id_vesa_dmt_timings(
        &self,
    ) -> Result<Vec<DisplayIdVesaDmtTimings>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut bitmaps = Vec::new();
        for block in blocks {
            if block.tag != 0x07 {
                continue;
            }
            if let DisplayIdDataBlockView::VesaDmtTimings { timings } = block.view()? {
                bitmaps.push(timings);
            }
        }
        Ok(bitmaps)
    }

    /// Read all CTA-861 VIC presence bitmaps from DisplayID extension blocks.
    pub fn display_id_cta_vic_timings(
        &self,
    ) -> Result<Vec<DisplayIdCtaVicTimings>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut bitmaps = Vec::new();
        for block in blocks {
            if block.tag != 0x08 {
                continue;
            }
            if let DisplayIdDataBlockView::CtaVicTimings { timings } = block.view()? {
                bitmaps.push(timings);
            }
        }
        Ok(bitmaps)
    }

    /// Read all vendor-specific data blocks (Tags `0x7E` and `0x7F`).
    pub fn display_id_vendor_specific(
        &self,
    ) -> Result<Vec<DisplayIdVendorSpecific>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut vendors = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x7E | 0x7F) {
                continue;
            }
            if let DisplayIdDataBlockView::VendorSpecific { vendor } = block.view()? {
                vendors.push(vendor);
            }
        }
        Ok(vendors)
    }

    /// Read all Display Device Data Blocks (Tag `0x0C`).
    pub fn display_id_display_device_data(
        &self,
    ) -> Result<Vec<DisplayIdDisplayDeviceData>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut devices = Vec::new();
        for block in blocks {
            if block.tag != 0x0C {
                continue;
            }
            if let DisplayIdDataBlockView::DisplayDeviceData { device } = block.view()? {
                devices.push(device);
            }
        }
        Ok(devices)
    }

    /// Read all Interface Power Sequencing Data Blocks (Tag `0x0D`).
    pub fn display_id_interface_power_sequencing(
        &self,
    ) -> Result<Vec<DisplayIdInterfacePowerSequencing>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut sequences = Vec::new();
        for block in blocks {
            if block.tag != 0x0D {
                continue;
            }
            if let DisplayIdDataBlockView::InterfacePowerSequencing { sequencing } = block.view()? {
                sequences.push(sequencing);
            }
        }
        Ok(sequences)
    }

    /// Read all Transfer Characteristics Data Blocks (Tag `0x0E`).
    pub fn display_id_transfer_characteristics(
        &self,
    ) -> Result<Vec<DisplayIdTransferCharacteristics>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut characteristics = Vec::new();
        for block in blocks {
            if block.tag != 0x0E {
                continue;
            }
            if let DisplayIdDataBlockView::TransferCharacteristics {
                characteristics: curves,
            } = block.view()?
            {
                characteristics.push(curves);
            }
        }
        Ok(characteristics)
    }

    /// Read all Brightness Luminance Range Data Blocks (Tag `0x2E`).
    pub fn display_id_brightness_luminance_ranges(
        &self,
    ) -> Result<Vec<DisplayIdBrightnessLuminanceRange>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut ranges = Vec::new();
        for block in blocks {
            if block.tag != 0x2E {
                continue;
            }
            if let DisplayIdDataBlockView::BrightnessLuminanceRange { range } = block.view()? {
                ranges.push(range);
            }
        }
        Ok(ranges)
    }

    /// Read detailed timings from this DisplayID extension block.
    pub fn display_id_detailed_timings(
        &self,
    ) -> Result<Vec<DisplayIdDetailedTiming>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut timings = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x03 | 0x22) {
                continue;
            }
            if let DisplayIdDataBlockView::DetailedTiming {
                timings: block_timings,
            } = block.view()?
            {
                timings.extend(block_timings);
            }
        }
        Ok(timings)
    }

    /// Read all Type II compressed timings from DisplayID extension blocks.
    pub fn display_id_type2_timings(&self) -> Result<Vec<DisplayIdType2Timing>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut timings = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x04) {
                continue;
            }
            if let DisplayIdDataBlockView::Type2Timing {
                timings: block_timings,
            } = block.view()?
            {
                timings.extend(block_timings);
            }
        }
        Ok(timings)
    }

    /// Read all Type III short timings from DisplayID extension blocks.
    pub fn display_id_type3_timings(&self) -> Result<Vec<DisplayIdType3Timing>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut timings = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x05) {
                continue;
            }
            if let DisplayIdDataBlockView::Type3Timing {
                timings: block_timings,
            } = block.view()?
            {
                timings.extend(block_timings);
            }
        }
        Ok(timings)
    }

    /// Read all Type V short timings from DisplayID extension blocks.
    pub fn display_id_type5_timings(&self) -> Result<Vec<DisplayIdType5Timing>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut timings = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x11) {
                continue;
            }
            if let DisplayIdDataBlockView::Type5Timing {
                timings: block_timings,
            } = block.view()?
            {
                timings.extend(block_timings);
            }
        }
        Ok(timings)
    }

    /// Read all Type VI detailed timings from DisplayID extension blocks.
    pub fn display_id_type6_timings(&self) -> Result<Vec<DisplayIdType6Timing>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut timings = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x13) {
                continue;
            }
            if let DisplayIdDataBlockView::Type6Timing {
                timings: block_timings,
            } = block.view()?
            {
                timings.extend(block_timings);
            }
        }
        Ok(timings)
    }

    /// Read all Type X formula-based timings from DisplayID extension blocks.
    pub fn display_id_type_x_timings(&self) -> Result<Vec<DisplayIdTypeXTiming>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut timings = Vec::new();
        for block in blocks {
            if !matches!(block.tag, 0x2A) {
                continue;
            }
            if let DisplayIdDataBlockView::TypeXTiming {
                timings: block_timings,
            } = block.view()?
            {
                timings.extend(block_timings);
            }
        }
        Ok(timings)
    }

    /// Read all DisplayID Adaptive Sync descriptors from DisplayID extension blocks.
    pub fn display_id_adaptive_sync_descriptors(
        &self,
    ) -> Result<Vec<DisplayIdAdaptiveSyncDescriptor>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut descriptors = Vec::new();
        for block in blocks {
            if block.tag != 0x2B {
                continue;
            }
            if let DisplayIdDataBlockView::AdaptiveSync {
                descriptors: block_descriptors,
            } = block.view()?
            {
                descriptors.extend(block_descriptors);
            }
        }
        Ok(descriptors)
    }

    /// Read all DisplayID ContainerID blocks from DisplayID extension blocks.
    pub fn display_id_container_ids(&self) -> Result<Vec<DisplayIdContainerId>, ExtensionError> {
        let blocks = self.display_id_data_blocks()?;
        let mut containers = Vec::new();
        for block in blocks {
            if block.tag != 0x29 {
                continue;
            }
            if let DisplayIdDataBlockView::ContainerId { container } = block.view()? {
                containers.push(container);
            }
        }
        Ok(containers)
    }

    /// Read the CTA-861 data-block collection without modifying the block.
    pub fn cta_data_blocks(&self) -> Result<Vec<CtaDataBlock>, ExtensionError> {
        if self.raw[0] != 0x02 {
            return Err(ExtensionError::NotCta861);
        }
        let dtd_offset = self.raw[2] as usize;
        let end = if dtd_offset == 0 { 127 } else { dtd_offset };
        if !(4..=127).contains(&end) {
            return Err(ExtensionError::InvalidDtdOffset { offset: end });
        }
        parse_cta_data_blocks(&self.raw[4..end], 4, dtd_offset == 0)
    }

    /// Read DisplayID Type VII VTDB timings from CTA-861 extended data blocks.
    pub fn cta_vtdb_type7_timings(&self) -> Result<Vec<DisplayIdDetailedTiming>, ExtensionError> {
        let blocks = self.cta_data_blocks()?;
        let mut timings = Vec::new();
        for block in blocks {
            if block.tag != 7 || block.payload.first().copied() != Some(0x22) {
                continue;
            }
            if let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType7 {
                timing, ..
            }) = block.view()?
            {
                timings.push(timing);
            }
        }
        Ok(timings)
    }

    /// Read all DisplayID Type VIII VTDB blocks from CTA-861 extended data
    /// blocks (extended tag `0x23`).
    pub fn cta_vtdb_type8_blocks(&self) -> Result<Vec<CtaVtdbType8>, ExtensionError> {
        let blocks = self.cta_data_blocks()?;
        let mut vtdbs = Vec::new();
        for block in blocks {
            if block.tag != 7 || block.payload.first().copied() != Some(0x23) {
                continue;
            }
            if let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType8(vtdb)) =
                block.view()?
            {
                vtdbs.push(vtdb);
            }
        }
        Ok(vtdbs)
    }

    /// Read DisplayID Type X VTDB timings from CTA-861 extended data blocks.
    pub fn cta_vtdb_type_x_timings(&self) -> Result<Vec<DisplayIdTypeXTiming>, ExtensionError> {
        let blocks = self.cta_data_blocks()?;
        let mut timings = Vec::new();
        for block in blocks {
            if block.tag != 7 || block.payload.first().copied() != Some(0x2A) {
                continue;
            }
            if let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbTypeX {
                timings: block_timings,
            }) = block.view()?
            {
                timings.extend(block_timings);
            }
        }
        Ok(timings)
    }

    /// Read all CTA-861 Video Format Preference Data Blocks (extended tag `0x0D`).
    pub fn cta_video_format_preferences(
        &self,
    ) -> Result<Vec<CtaVideoFormatPreference>, ExtensionError> {
        let blocks = self.cta_data_blocks()?;
        let mut preferences = Vec::new();
        for block in blocks {
            if block.tag != 7 || block.payload.first().copied() != Some(0x0D) {
                continue;
            }
            if let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VideoFormatPreference(
                preference,
            )) = block.view()?
            {
                preferences.push(preference);
            }
        }
        Ok(preferences)
    }

    /// Read all CTA-861 HDMI Audio Data Blocks (extended tag `0x12`).
    pub fn cta_hdmi_audio_blocks(&self) -> Result<Vec<CtaHdmiAudio>, ExtensionError> {
        let blocks = self.cta_data_blocks()?;
        let mut audio_blocks = Vec::new();
        for block in blocks {
            if block.tag != 7 || block.payload.first().copied() != Some(0x12) {
                continue;
            }
            if let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(audio)) =
                block.view()?
            {
                audio_blocks.push(audio);
            }
        }
        Ok(audio_blocks)
    }

    /// Read all CTA-861 Room Configuration Data Blocks (extended tag `0x13`).
    pub fn cta_room_configurations(&self) -> Result<Vec<CtaRoomConfiguration>, ExtensionError> {
        let blocks = self.cta_data_blocks()?;
        let mut rooms = Vec::new();
        for block in blocks {
            if block.tag != 7 || block.payload.first().copied() != Some(0x13) {
                continue;
            }
            if let CtaDataBlockView::Extended(CtaExtendedDataBlockView::RoomConfiguration(room)) =
                block.view()?
            {
                rooms.push(room);
            }
        }
        Ok(rooms)
    }

    /// Read all CTA-861 Speaker Location Data Blocks (extended tag `0x14`).
    pub fn cta_speaker_location_blocks(
        &self,
    ) -> Result<Vec<CtaSpeakerLocationDataBlock>, ExtensionError> {
        let blocks = self.cta_data_blocks()?;
        let mut locations = Vec::new();
        for block in blocks {
            if block.tag != 7 || block.payload.first().copied() != Some(0x14) {
                continue;
            }
            if let CtaDataBlockView::Extended(CtaExtendedDataBlockView::SpeakerLocation(
                speaker_locations,
            )) = block.view()?
            {
                locations.push(speaker_locations);
            }
        }
        Ok(locations)
    }

    /// Read all CTA Native Video Resolution Data Blocks (extended tag `0x08`).
    pub fn cta_native_video_resolutions(
        &self,
    ) -> Result<Vec<CtaNativeVideoResolution>, ExtensionError> {
        let blocks = self.cta_data_blocks()?;
        let mut resolutions = Vec::new();
        for block in blocks {
            if block.tag != 7 || block.payload.first().copied() != Some(0x08) {
                continue;
            }
            if let CtaDataBlockView::Extended(CtaExtendedDataBlockView::NativeVideoResolution(
                resolution,
            )) = block.view()?
            {
                resolutions.push(resolution);
            }
        }
        Ok(resolutions)
    }

    /// Read all HDMI Forum Source-Based Tone Mapping Data Blocks (extended tag
    /// `0x7A`).
    pub fn cta_hdmi_forum_sbtm_blocks(&self) -> Result<Vec<CtaHdmiForumSbtm>, ExtensionError> {
        let blocks = self.cta_data_blocks()?;
        let mut sbtm_blocks = Vec::new();
        for block in blocks {
            if block.tag != 7 || block.payload.first().copied() != Some(0x7A) {
                continue;
            }
            if let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSbtm(sbtm)) =
                block.view()?
            {
                sbtm_blocks.push(sbtm);
            }
        }
        Ok(sbtm_blocks)
    }

    /// Read all VESA Display Device Data Blocks (extended tag `0x02`).
    pub fn cta_vesa_display_device_blocks(
        &self,
    ) -> Result<Vec<CtaVesaDisplayDevice>, ExtensionError> {
        let blocks = self.cta_data_blocks()?;
        let mut devices = Vec::new();
        for block in blocks {
            if block.tag != 7 || block.payload.first().copied() != Some(0x02) {
                continue;
            }
            if let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VesaDisplayDevice(device)) =
                block.view()?
            {
                devices.push(device);
            }
        }
        Ok(devices)
    }

    /// Read all CTA-861 Vendor-Specific Video Data Blocks (extended tag `0x01`).
    pub fn cta_vendor_specific_video_blocks(
        &self,
    ) -> Result<Vec<CtaVendorSpecificVideoBlock>, ExtensionError> {
        let blocks = self.cta_data_blocks()?;
        let mut vendors = Vec::new();
        for block in blocks {
            if block.tag != 7 || block.payload.first().copied() != Some(0x01) {
                continue;
            }
            if let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
                vendor,
            )) = block.view()?
            {
                vendors.push(vendor);
            }
        }
        Ok(vendors)
    }

    /// Read all CTA-861 Vendor-Specific Audio Data Blocks (extended tag `0x11`).
    pub fn cta_vendor_specific_audio_blocks(
        &self,
    ) -> Result<Vec<CtaVendorSpecificAudioBlock>, ExtensionError> {
        let blocks = self.cta_data_blocks()?;
        let mut vendors = Vec::new();
        for block in blocks {
            if block.tag != 7 || block.payload.first().copied() != Some(0x11) {
                continue;
            }
            if let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificAudio(
                vendor,
            )) = block.view()?
            {
                vendors.push(vendor);
            }
        }
        Ok(vendors)
    }

    /// Read the extension block count declared by an HDMI Forum EDID
    /// Extension Override Data Block (CTA-861 extended tag `0x78`).
    ///
    /// Returns `None` when this is not a CTA-861 extension or the data block
    /// is absent. The value overrides the base block's extension-count byte
    /// for HDMI 2.1 displays that use the legacy count `1` plus an override.
    #[must_use]
    pub fn cta_hdmi_forum_extension_count(&self) -> Option<u8> {
        cta_eeodb_block_count(&self.raw)
    }

    /// Overwrite the HDMI Forum EDID Extension Override Data Block count.
    ///
    /// Returns `false` when this block carries no override data block.
    pub(crate) fn set_cta_hdmi_forum_extension_count(&mut self, count: u8) -> bool {
        let Some(offset) = cta_eeodb_offset(&self.raw) else {
            return false;
        };
        self.raw[offset + 2] = count;
        self.update_checksum();
        true
    }

    /// Query resolved YCbCr 4:2:0 capabilities for this CTA-861 block.
    pub fn cta_y420_support(&self) -> Result<CtaY420Support, ExtensionError> {
        let blocks = self.cta_data_blocks()?;
        CtaY420Support::resolve_from_blocks(&blocks)
    }

    /// Read and validate the CTA-861 extension header and capability flags.
    pub fn cta_header(&self) -> Result<CtaHeader, ExtensionError> {
        if self.raw[0] != 0x02 {
            return Err(ExtensionError::NotCta861);
        }
        let dtd_offset = self.raw[2];
        if dtd_offset != 0 && !(4..=127).contains(&dtd_offset) {
            return Err(ExtensionError::InvalidDtdOffset {
                offset: dtd_offset as usize,
            });
        }
        let flags = self.raw[3];
        Ok(CtaHeader {
            revision: self.raw[1],
            dtd_offset,
            native_dtd_count: flags & 0x0F,
            underscan: flags & 0x80 != 0,
            basic_audio: flags & 0x40 != 0,
            ycbcr_444: flags & 0x20 != 0,
            ycbcr_422: flags & 0x10 != 0,
        })
    }

    /// Replace CTA capability flags and native DTD count without changing layout.
    pub fn set_cta_header(&mut self, header: CtaHeader) -> Result<(), ExtensionWriteError> {
        let current = self.cta_header().map_err(map_cta_extension_write_error)?;
        let current_offset = current.dtd_offset;
        if header.dtd_offset != current_offset {
            return Err(ExtensionWriteError::InvalidDtdOffset {
                offset: header.dtd_offset as usize,
            });
        }
        // Validate the existing collection before creating a candidate block.
        self.cta_data_blocks()
            .map_err(map_cta_extension_write_error)?;
        let populated_dtds = self
            .cta_detailed_timings_flagged()
            .map_err(map_cta_extension_write_error)?
            .len();
        let maximum_native = populated_dtds.min(0x0F);
        if usize::from(header.native_dtd_count) > maximum_native {
            return Err(ExtensionWriteError::CtaDtdsTooLong {
                count: usize::from(header.native_dtd_count),
                maximum: maximum_native,
            });
        }

        let mut candidate = self.clone();
        candidate.raw[1] = header.revision;
        candidate.raw[3] = u8::from(header.underscan) << 7
            | u8::from(header.basic_audio) << 6
            | u8::from(header.ycbcr_444) << 5
            | u8::from(header.ycbcr_422) << 4
            | header.native_dtd_count;
        candidate.update_checksum();
        *self = candidate;
        Ok(())
    }

    /// Set CTA capability flags while retaining the current revision, layout, and native count.
    pub fn set_cta_capabilities(
        &mut self,
        underscan: bool,
        basic_audio: bool,
        ycbcr_444: bool,
        ycbcr_422: bool,
    ) -> Result<(), ExtensionWriteError> {
        let header = self.cta_header().map_err(map_cta_extension_write_error)?;
        self.set_cta_header(CtaHeader {
            revision: header.revision,
            dtd_offset: header.dtd_offset,
            native_dtd_count: header.native_dtd_count,
            underscan,
            basic_audio,
            ycbcr_444,
            ycbcr_422,
        })
    }

    /// Replace the CTA DTD collection, rebuilding its offset, native count, layout, and checksum.
    pub fn replace_cta_detailed_timings(
        &mut self,
        timings: &[crate::timing::DetailedTiming],
    ) -> Result<(), ExtensionWriteError> {
        if self.raw[0] != 0x02 {
            return Err(ExtensionWriteError::NotCta861);
        }
        let blocks = self
            .cta_data_blocks()
            .map_err(map_cta_extension_write_error)?;
        let old_flags = self.raw[3] & 0xF0;
        let mut rebuilt = Self::from_cta_data_blocks_and_timings(self.raw[1], &blocks, timings)?;
        rebuilt.raw[3] = old_flags | rebuilt.raw[3] & 0x0F;
        rebuilt.update_checksum();
        *self = rebuilt;
        Ok(())
    }

    /// Read progressive Detailed Timing Descriptors from this CTA-861 extension block.
    pub fn cta_detailed_timings(
        &self,
    ) -> Result<Vec<crate::timing::DetailedTiming>, ExtensionError> {
        let flagged = self.cta_detailed_timings_flagged()?;
        Ok(flagged
            .into_iter()
            .filter_map(|dtd| (!dtd.flags.interlaced()).then_some(dtd.timing))
            .collect())
    }

    /// Read Detailed Timing Descriptors with flags from this CTA-861 extension block.
    pub fn cta_detailed_timings_flagged(
        &self,
    ) -> Result<Vec<crate::edid::DecodedDtd>, ExtensionError> {
        if self.raw[0] != 0x02 {
            return Err(ExtensionError::NotCta861);
        }
        let dtd_offset = self.raw[2] as usize;
        if dtd_offset == 0 {
            return Ok(Vec::new());
        }
        if !(4..=127).contains(&dtd_offset) {
            return Err(ExtensionError::InvalidDtdOffset { offset: dtd_offset });
        }
        let mut dtds = Vec::new();
        let mut offset = dtd_offset;
        while offset + 18 <= 127 {
            let slice = &self.raw[offset..offset + 18];
            if slice[0] == 0 && slice[1] == 0 {
                break;
            }
            if let Some(decoded) = crate::edid::decode_dtd_bytes(slice) {
                dtds.push(decoded);
            }
            offset += 18;
        }
        Ok(dtds)
    }
}

fn parse_display_id_data_blocks(
    data: &[u8],
    base_offset: usize,
) -> Result<Vec<DisplayIdDataBlock>, ExtensionError> {
    let mut blocks = Vec::new();
    let mut offset = 0;
    while offset < data.len() {
        // An all-zero remainder is padding, including a one- or two-byte tail.
        if data[offset..].iter().all(|&byte| byte == 0) {
            break;
        }
        let available_header = data.len() - offset;
        if available_header < 3 {
            return Err(ExtensionError::TruncatedDisplayIdDataBlockHeader {
                offset: base_offset + offset,
                available: available_header,
            });
        }
        let tag = data[offset];
        let revision = data[offset + 1];
        let length = data[offset + 2] as usize;
        // DisplayID pads the unused tail with zeros. A zero-length Product
        // Identification header cannot describe a real block, so treat it as
        // the end of the data-block collection.
        if tag == 0 && length == 0 {
            break;
        }
        let payload_start = offset + 3;
        let available = data.len() - payload_start;
        if length > available {
            return Err(ExtensionError::TruncatedDisplayIdDataBlock {
                offset: base_offset + offset,
                tag,
                length,
                available,
            });
        }
        blocks.push(DisplayIdDataBlock {
            tag,
            revision,
            payload: data[payload_start..payload_start + length].to_vec(),
        });
        offset = payload_start + length;
    }
    Ok(blocks)
}

fn cta_eeodb_offset(block: &[u8]) -> Option<usize> {
    if block.len() < 128 || block[0] != 0x02 || block[1] < 3 {
        return None;
    }
    let dtd_offset = block[2] as usize;
    if dtd_offset != 0 && !(7..=127).contains(&dtd_offset) {
        return None;
    }
    // HDMI 2.1 requires a single EEODB as the first data block of Block 1:
    // header 0xE2 (extended tag, length 2), extended tag 0x78, then the count.
    if block[4] == 0xE2 && block[5] == 0x78 {
        return Some(4);
    }
    None
}

pub(crate) fn cta_eeodb_block_count(block: &[u8]) -> Option<u8> {
    cta_eeodb_offset(block).map(|offset| block[offset + 2])
}

fn parse_cta_data_blocks(
    data: &[u8],
    base_offset: usize,
    stop_at_zero_padding: bool,
) -> Result<Vec<CtaDataBlock>, ExtensionError> {
    let mut blocks = Vec::new();
    let mut offset = 0;
    while offset < data.len() {
        let header = data[offset];
        if header == 0 && stop_at_zero_padding {
            break;
        }
        let tag = header >> 5;
        let length = (header & 0x1F) as usize;
        let payload_start = offset + 1;
        let payload_end = payload_start + length;
        if payload_end > data.len() {
            return Err(ExtensionError::TruncatedDataBlock {
                offset: base_offset + offset,
                length,
            });
        }
        blocks.push(CtaDataBlock {
            tag,
            payload: data[payload_start..payload_end].to_vec(),
        });
        offset = payload_end;
    }
    Ok(blocks)
}

#[cfg(test)]
mod tests {
    use super::{
        CtaAdaptiveSync, CtaAudioDescriptor, CtaAudioFormat, CtaColorimetry, CtaDataBlock,
        CtaDataBlockView, CtaDolbyAudio, CtaDolbyVisionChromaticity, CtaDolbyVisionDeepColor,
        CtaDolbyVisionInterface, CtaDolbyVisionV0, CtaDolbyVisionVsvdb, CtaExtendedDataBlockView,
        CtaHdmiAudio3dLayout, CtaHdmiAudio3dSpeakerAllocation, CtaHdmiForumEeodb, CtaHdmiForumSbtm,
        CtaHdmiForumSinkCapability, CtaHdr10PlusVsvdb, CtaInfoFrameDataBlock, CtaInfoFrameEntry,
        CtaNativeVideoResolution, CtaNativeVideoResolutionImageSize, CtaRoomConfiguration,
        CtaSbtmBrightness, CtaSbtmChromaticities, CtaSbtmChromaticityPoint, CtaSbtmDrdm,
        CtaSbtmGamut, CtaSbtmGrdmSupport, CtaSbtmHgigDrdm, CtaSbtmTonePoint, CtaSpeakerAllocation,
        CtaSpeakerCoordinates, CtaSpeakerLocation, CtaSpeakerLocationDataBlock,
        CtaVendorSpecificAudioBlock, CtaVendorSpecificBlock, CtaVendorSpecificVideoBlock,
        CtaVesaAnalogInterface, CtaVesaChromaticity, CtaVesaContentProtection,
        CtaVesaDefaultOrientation, CtaVesaDisplayDevice, CtaVesaDisplayInterface, CtaVesaDithering,
        CtaVesaFrameRateConversion, CtaVesaRotationCapability, CtaVesaScanDirection,
        CtaVesaSubpixelLayout, CtaVesaZeroPixelLocation, CtaVideoCapability,
        CtaVideoFormatPreference, CtaVideoFormatPreferenceReference, CtaVideoMode, CtaVtdbType8,
        CtaY420Support, DisplayIdAnalogInterfaceType, DisplayIdAspectRatio,
        DisplayIdBrightnessLuminanceRange, DisplayIdColorCharacteristics, DisplayIdColorPoint,
        DisplayIdColorPrimaries, DisplayIdColorSpace, DisplayIdContentProtection,
        DisplayIdCtaVicTimings, DisplayIdDataBlock, DisplayIdDataBlockView,
        DisplayIdDefaultOrientation, DisplayIdDetailedTiming, DisplayIdDeviceTechnology,
        DisplayIdDisplayDeviceData, DisplayIdDisplayInterface, DisplayIdDisplayParameters,
        DisplayIdDynamicVideoTimingRange, DisplayIdFormulaTiming, DisplayIdHeader,
        DisplayIdInterfaceFeatures, DisplayIdInterfaceType, DisplayIdOperatingMode,
        DisplayIdProductIdentification, DisplayIdRotationCapability, DisplayIdScanDirection,
        DisplayIdSpreadSpectrum, DisplayIdStereo3d, DisplayIdStereoInterface,
        DisplayIdStereoMethod, DisplayIdStereoMirroring, DisplayIdStereoTimingCodeGroup,
        DisplayIdStereoTimingScope, DisplayIdStringBlock, DisplayIdSubpixelLayout,
        DisplayIdTiledDisplayTopology, DisplayIdTransferCharacteristics, DisplayIdTransferCurve,
        DisplayIdTypeXTiming, DisplayIdVendorSpecific, DisplayIdVesaDmtTimings,
        DisplayIdZeroPixelLocation, ExtensionError, ExtensionKind, ExtensionWriteError,
    };
    use crate::edid::EdidBlock;

    #[test]
    fn identifies_cta_and_reads_data_blocks() {
        let mut block = EdidBlock::new_default();
        block.raw[0] = 0x02;
        block.raw[1] = 3;
        block.raw[2] = 9;
        block.raw[4] = (2 << 5) | 3;
        block.raw[5..8].copy_from_slice(&[0x01, 0x02, 0x03]);
        block.update_checksum();

        assert_eq!(
            block.extension_kind(),
            ExtensionKind::Cta861 { revision: 3 }
        );
        assert_eq!(
            block.cta_data_blocks().unwrap()[0].payload,
            vec![0x01, 0x02, 0x03]
        );
    }

    #[test]
    fn rejects_truncated_cta_data_block() {
        let mut block = EdidBlock::new_default();
        block.raw[0] = 0x02;
        block.raw[2] = 6;
        block.raw[4] = (1 << 5) | 3;
        block.update_checksum();
        assert!(matches!(
            block.cta_data_blocks(),
            Err(ExtensionError::TruncatedDataBlock {
                offset: 4,
                length: 3
            })
        ));
    }

    #[test]
    fn identifies_displayid_and_unknown_extensions() {
        let mut display_id = EdidBlock::new_default();
        display_id.raw[0] = 0x70;
        display_id.raw[1] = 0x20;
        assert_eq!(
            display_id.extension_kind(),
            ExtensionKind::DisplayId { version: 0x20 }
        );

        let mut unknown = EdidBlock::new_default();
        unknown.raw[0] = 0x99;
        assert_eq!(
            unknown.extension_kind(),
            ExtensionKind::Unknown { tag: 0x99 }
        );
    }

    #[test]
    fn typed_cta_views_decode_video_audio_hdr_and_adaptive_sync() {
        let video = CtaDataBlock {
            tag: 2,
            payload: vec![0x80 | 16, 16],
        };
        assert_eq!(
            video.view().unwrap(),
            CtaDataBlockView::Video {
                modes: vec![
                    CtaVideoMode {
                        vic: 16,
                        native: true,
                    },
                    CtaVideoMode {
                        vic: 16,
                        native: false,
                    },
                ],
            }
        );

        let audio = CtaDataBlock {
            tag: 1,
            payload: vec![0x09, 0x07, 0x07, 0x15, 0x07, 0x0F],
        };
        match audio.view().unwrap() {
            CtaDataBlockView::Audio { descriptors } => {
                assert_eq!(descriptors.len(), 2);
                assert_eq!(descriptors[0].format, 1);
                assert_eq!(descriptors[0].channels, 2);
                assert_eq!(descriptors[0].sample_rates, 0x07);
                assert_eq!(descriptors[0].format_specific, 0x07);
            }
            other => panic!("unexpected CTA view: {other:?}"),
        }

        let hdr = CtaDataBlock {
            tag: 7,
            payload: vec![0x06, 0x07, 0x01, 0x40, 0x20, 0x01],
        };
        assert_eq!(
            hdr.view().unwrap(),
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdrStaticMetadata {
                eotf_flags: 0x07,
                metadata_descriptor_flags: 0x01,
                max_luminance: Some(0x40),
                max_frame_average_luminance: Some(0x20),
                min_luminance: Some(0x01),
                raw: vec![0x06, 0x07, 0x01, 0x40, 0x20, 0x01],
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
    }

    #[test]
    fn cta_adaptive_sync_roundtrip_modification_and_boundary_rejection() {
        // Parse valid block with extra tail bytes
        let block = CtaDataBlock {
            tag: 7,
            payload: vec![0x1A, 0x05, 48, 144, 0xDE, 0xAD],
        };
        let view = block.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::AdaptiveSync(mut sync)) = view
        else {
            panic!("expected AdaptiveSync view");
        };
        assert_eq!(sync.flags, 0x05);
        assert_eq!(sync.min_refresh_hz, 48);
        assert_eq!(sync.max_refresh_hz, 144);
        assert_eq!(sync.raw, vec![0x1A, 0x05, 48, 144, 0xDE, 0xAD]);

        // Unmodified round-trip preserves raw tail
        let encoded =
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::AdaptiveSync(sync.clone()))
                .to_data_block()
                .unwrap();
        assert_eq!(encoded, block);

        // Modifying fields updates payload while preserving tail
        sync.min_refresh_hz = 60;
        sync.max_refresh_hz = 240;
        sync.flags = 0x07;
        let modified_block =
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::AdaptiveSync(sync.clone()))
                .to_data_block()
                .unwrap();
        assert_eq!(
            modified_block.payload,
            vec![0x1A, 0x07, 60, 240, 0xDE, 0xAD]
        );

        // Constructor creates valid block
        let created = CtaAdaptiveSync::new(1, 255, 0x01).unwrap();
        assert_eq!(created.min_refresh_hz, 1);
        assert_eq!(created.max_refresh_hz, 255);
        assert_eq!(created.raw, vec![0x1A, 0x01, 1, 255]);

        // Constructor rejects reverse range and zero
        assert!(matches!(
            CtaAdaptiveSync::new(144, 48, 0),
            Err(ExtensionWriteError::InvalidRefreshRateRange {
                min_refresh_hz: 144,
                max_refresh_hz: 48
            })
        ));
        assert!(matches!(
            CtaAdaptiveSync::new(0, 144, 0),
            Err(ExtensionWriteError::InvalidRefreshRateRange {
                min_refresh_hz: 0,
                max_refresh_hz: 144
            })
        ));

        // Parser rejects reverse range, zero, and truncated payloads
        let reverse_block = CtaDataBlock {
            tag: 7,
            payload: vec![0x1A, 0x01, 144, 48],
        };
        assert!(matches!(
            reverse_block.view(),
            Err(ExtensionError::InvalidRefreshRateRange {
                min_refresh_hz: 144,
                max_refresh_hz: 48
            })
        ));
        let zero_block = CtaDataBlock {
            tag: 7,
            payload: vec![0x1A, 0x01, 0, 144],
        };
        assert!(matches!(
            zero_block.view(),
            Err(ExtensionError::InvalidRefreshRateRange {
                min_refresh_hz: 0,
                max_refresh_hz: 144
            })
        ));
        let truncated_block = CtaDataBlock {
            tag: 7,
            payload: vec![0x1A, 0x01, 48],
        };
        assert!(matches!(
            truncated_block.view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x1A,
                length: 3,
                minimum: 4
            })
        ));
    }
    #[test]
    fn cta_audio_descriptor_semantic_accessors_and_roundtrip() {
        // LPCM: 2 channels, 48/44.1/32 kHz, 24/20/16-bit.
        let lpcm = CtaAudioDescriptor {
            format: 1,
            channels: 2,
            sample_rates: 0b000_0111,
            format_specific: 0b111,
        };
        assert_eq!(lpcm.format_kind(), CtaAudioFormat::Lpcm);
        assert!(lpcm.supports_sample_rate(48));
        assert!(lpcm.supports_sample_rate(44));
        assert!(lpcm.supports_sample_rate(32));
        assert!(!lpcm.supports_sample_rate(192));
        assert!(lpcm.lpcm_supports_sample_size(16));
        assert!(lpcm.lpcm_supports_sample_size(20));
        assert!(lpcm.lpcm_supports_sample_size(24));
        assert_eq!(lpcm.lpcm_sample_size_bits(), &[16, 20, 24]);

        // A descriptor supporting only 16+20-bit must not report 24-bit.
        let partial = CtaAudioDescriptor {
            format: 1,
            channels: 2,
            sample_rates: 0b000_0111,
            format_specific: 0b011,
        };
        assert_eq!(partial.lpcm_sample_size_bits(), &[16, 20]);
        assert!(partial.lpcm_supports_sample_size(16));
        assert!(partial.lpcm_supports_sample_size(20));
        assert!(!partial.lpcm_supports_sample_size(24));
        assert_eq!(lpcm.channels, 2);

        // Compressed format: AC-3 has no LPCM sample size.
        let ac3 = CtaAudioDescriptor {
            format: 2,
            channels: 6,
            sample_rates: 0b000_0111,
            format_specific: 0x40,
        };
        assert_eq!(ac3.format_kind(), CtaAudioFormat::Ac3);
        assert_eq!(ac3.lpcm_sample_size_bits(), &[]);
        assert!(!ac3.lpcm_supports_sample_size(16));

        // Extended format (format code 15) maps to Extended.
        let ext = CtaAudioDescriptor {
            format: 15,
            channels: 8,
            sample_rates: 0,
            format_specific: 0xD8,
        };
        assert_eq!(ext.format_kind(), CtaAudioFormat::Extended);

        // Unknown format code maps to Reserved.
        let unknown = CtaAudioDescriptor {
            format: 0,
            channels: 2,
            sample_rates: 0,
            format_specific: 0,
        };
        assert_eq!(unknown.format_kind(), CtaAudioFormat::Reserved);

        // Round-trip a mixed audio list (LPCM + compressed + unknown) preserves bytes.
        let block = CtaDataBlock {
            tag: 1,
            payload: vec![
                (1 << 3) | (2 - 1),
                0b000_0111,
                0b111, // LPCM
                (2 << 3) | (6 - 1),
                0b000_0111,
                0x40, // AC-3
                (7 << 3) | (5 - 1),
                0b000_0111,
                0x2A, // DTS
            ],
        };
        let view = block.view().unwrap();
        let CtaDataBlockView::Audio { descriptors } = &view else {
            panic!("expected Audio view");
        };
        assert_eq!(descriptors.len(), 3);
        assert_eq!(descriptors[0].format_kind(), CtaAudioFormat::Lpcm);
        assert_eq!(descriptors[1].format_kind(), CtaAudioFormat::Ac3);
        assert_eq!(descriptors[2].format_kind(), CtaAudioFormat::Dts);
        assert_eq!(view.to_data_block().unwrap(), block);

        // A reserved format code is rejected by the checked writer.
        let reserved = CtaDataBlockView::Audio {
            descriptors: vec![CtaAudioDescriptor {
                format: 0,
                channels: 2,
                sample_rates: 0,
                format_specific: 0,
            }],
        };
        assert!(matches!(
            reserved.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaAudioFormat {
                index: 0,
                format: 0
            })
        ));

        // Reject channel count outside 1..=8.
        let bad_channels = CtaDataBlockView::Audio {
            descriptors: vec![CtaAudioDescriptor {
                format: 1,
                channels: 9,
                sample_rates: 0,
                format_specific: 0,
            }],
        };
        assert!(matches!(
            bad_channels.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaAudioChannels {
                index: 0,
                channels: 9
            })
        ));

        // Reject format code outside 1..=15.
        let bad_format = CtaDataBlockView::Audio {
            descriptors: vec![CtaAudioDescriptor {
                format: 16,
                channels: 2,
                sample_rates: 0,
                format_specific: 0,
            }],
        };
        assert!(matches!(
            bad_format.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaAudioFormat {
                index: 0,
                format: 16
            })
        ));
    }

    #[test]
    fn cta_y420_video_and_capability_map_roundtrip_and_query() {
        let vdb = CtaDataBlock {
            tag: 2,
            payload: vec![16, 97, 107], // SVD 0: VIC 16, SVD 1: VIC 97, SVD 2: VIC 107
        };
        let y420_vdb = CtaDataBlock {
            tag: 7,
            payload: vec![0x0E, 96], // VIC 96 (4:2:0 only)
        };
        let y420_cmdb = CtaDataBlock {
            tag: 7,
            payload: vec![0x0F, 0b0000_0010], // SVD 1 (VIC 97) is 4:2:0 capable
        };

        // Verify views
        let y420_vdb_view = y420_vdb.view().unwrap();
        assert_eq!(
            y420_vdb_view,
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::Y420Video {
                modes: vec![CtaVideoMode {
                    vic: 96,
                    native: false
                }]
            })
        );
        assert_eq!(y420_vdb_view.to_data_block().unwrap(), y420_vdb);

        let y420_cmdb_view = y420_cmdb.view().unwrap();
        assert_eq!(
            y420_cmdb_view,
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::Y420CapabilityMap {
                raw: vec![0x0F, 0b0000_0010],
            })
        );
        assert_eq!(y420_cmdb_view.to_data_block().unwrap(), y420_cmdb);

        // Test resolution
        let blocks = vec![vdb.clone(), y420_vdb.clone(), y420_cmdb.clone()];
        let support = CtaY420Support::resolve_from_blocks(&blocks).unwrap();
        assert!(!support.supports_vic(16));
        assert!(support.supports_vic(97));
        assert!(!support.is_420_only(97));
        assert!(support.supports_vic(96));
        assert!(support.is_420_only(96));
        assert_eq!(support.all_420_vics(), vec![97, 96]);

        // Test out of range error
        let invalid_cmdb = CtaDataBlock {
            tag: 7,
            payload: vec![0x0F, 0b0001_0000], // SVD 4 (out of range, only 3 exist)
        };
        let err_blocks = vec![vdb.clone(), invalid_cmdb];
        assert!(matches!(
            CtaY420Support::resolve_from_blocks(&err_blocks),
            Err(ExtensionError::Y420CapabilityMapIndexOutOfRange {
                index: 4,
                available_svds: 3
            })
        ));

        // Test missing VDB error
        let no_vdb_blocks = vec![y420_cmdb];
        assert!(matches!(
            CtaY420Support::resolve_from_blocks(&no_vdb_blocks),
            Err(ExtensionError::Y420CapabilityMapMissingVideoDataBlock)
        ));
    }

    #[test]
    fn display_id_dynamic_video_timing_range_roundtrip_query_and_rejection() {
        // 1. Decode valid Tag 0x25 block (451,310 kHz, 48-165 Hz, seamless = true)
        // 451,310 kHz -> minus 1 is 451,309 = 0x06E2ED -> bytes [0xED, 0xE2, 0x06]
        // 48 Hz min -> 0x30
        // 165 Hz max -> 165 = 0x00A5 -> lower 0xA5, upper 0x00
        // seamless flag -> bit 7 = 0x80
        let payload = vec![
            0xED, 0xE2, 0x06, // min pixel clock (451,310 kHz)
            0xED, 0xE2, 0x06, // max pixel clock (451,310 kHz)
            48,   // min vfreq
            165,  // max vfreq lower
            0x80, // seamless flag
        ];
        let block = DisplayIdDataBlock {
            tag: 0x25,
            revision: 0,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::DynamicVideoTimingRange { range } = &view else {
            panic!("expected DynamicVideoTimingRange view");
        };
        assert_eq!(range.min_pixel_clock_khz, 451_310);
        assert_eq!(range.max_pixel_clock_khz, 451_310);
        assert_eq!(range.min_vfreq_hz, 48);
        assert_eq!(range.max_vfreq_hz, 165);
        assert!(range.seamless_dynamic_video_timing);
        assert_eq!(range.raw, payload);

        // Lossless round-trip
        let encoded = view.to_data_block().unwrap();
        assert_eq!(encoded, block);

        // Query from EdidBlock
        let edid_block =
            EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&block))
                .unwrap();
        let ranges = edid_block.display_id_dynamic_video_timing_ranges().unwrap();
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0].min_vfreq_hz, 48);
        assert_eq!(ranges[0].max_vfreq_hz, 165);
        // Mutation test
        let mut modified_range: DisplayIdDynamicVideoTimingRange = range.clone();
        modified_range.max_vfreq_hz = 240;
        modified_range.seamless_dynamic_video_timing = false;
        let modified_view = DisplayIdDataBlockView::DynamicVideoTimingRange {
            range: modified_range,
        };
        let modified_block = modified_view.to_data_block().unwrap();
        assert_eq!(modified_block.payload[7], 240);
        assert_eq!(modified_block.payload[8], 0x00);

        // Rejection tests: min clock > max clock
        let invalid_clock = DisplayIdDataBlock {
            tag: 0x25,
            revision: 0,
            payload: vec![0xFF, 0xE2, 0x06, 0x00, 0xE2, 0x06, 48, 165, 0x80],
        };
        assert!(matches!(
            invalid_clock.view(),
            Err(ExtensionError::InvalidDisplayIdDynamicRange { .. })
        ));

        // Rejection tests: min vfreq > max vfreq
        let invalid_vfreq = DisplayIdDataBlock {
            tag: 0x25,
            revision: 0,
            payload: vec![0xED, 0xE2, 0x06, 0xED, 0xE2, 0x06, 165, 48, 0x80],
        };
        assert!(matches!(
            invalid_vfreq.view(),
            Err(ExtensionError::InvalidDisplayIdDynamicRange { .. })
        ));
    }

    #[test]
    fn display_id_video_timing_range_limits_1x_roundtrip() {
        // Tag 0x09 (1.x) fixed 15-byte payload:
        // 148,500 kHz min/max (10 kHz units -> 14849 => 0x3A01), hfreq 30..100 kHz,
        // min h-blank 160, vfreq 48..165 Hz, min v-blank 3, flags 0xF0.
        let payload = vec![
            0x01, 0x3A, 0x00, // min pixel clock (10 kHz units)
            0x01, 0x3A, 0x00, // max pixel clock (10 kHz units)
            30,   // min hfreq
            100,  // max hfreq
            0xA0, 0x00, // min h blanking
            48,   // min vfreq
            165,  // max vfreq
            0x03, 0x00, // min v blanking
            0xF0, // flags: interlaced | CVT | CVT-RB | discrete
        ];
        let block = DisplayIdDataBlock {
            tag: 0x09,
            revision: 0,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::VideoTimingRange1x { range } = &view else {
            panic!("expected VideoTimingRange1x view");
        };
        assert_eq!(range.min_pixel_clock_khz, 148_500);
        assert_eq!(range.max_pixel_clock_khz, 148_500);
        assert_eq!(range.min_hfreq_khz, 30);
        assert_eq!(range.max_hfreq_khz, 100);
        assert_eq!(range.min_h_blanking, 160);
        assert_eq!(range.min_vfreq_hz, 48);
        assert_eq!(range.max_vfreq_hz, 165);
        assert_eq!(range.min_v_blanking, 3);
        assert!(range.supports_interlaced);
        assert!(range.supports_cvt);
        assert!(range.supports_cvt_reduced_blanking);
        assert!(range.discrete_frequency);
        assert_eq!(range.raw, payload);

        // Lossless round-trip.
        let encoded = view.to_data_block().unwrap();
        assert_eq!(encoded.tag, 0x09);
        assert_eq!(encoded, block);

        // Reject non-multiple-of-10 kHz clock on encode.
        let mut invalid = range.clone();
        invalid.min_pixel_clock_khz = 148_505;
        let bad_view = DisplayIdDataBlockView::VideoTimingRange1x { range: invalid };
        assert!(matches!(
            bad_view.to_data_block_with_tag(0x09),
            Err(ExtensionWriteError::InvalidDisplayIdDynamicRange { .. })
        ));

        // Reject a payload that is not exactly 15 bytes.
        let short = DisplayIdDataBlock {
            tag: 0x09,
            revision: 0,
            payload: vec![0; 14],
        };
        assert!(matches!(
            short.view(),
            Err(ExtensionError::InvalidDisplayIdDataBlockLength { tag: 0x09, .. })
        ));
    }

    #[test]
    fn display_id_type_iv_enumerated_timing_roundtrip() {
        // Tag 0x06 (1.x Type IV) shares the DMT/VIC/HDMI-VIC structure of 0x23.
        // revision 0x40 = code_type 1 (CTA VIC), 1-byte codes.
        let block = DisplayIdDataBlock {
            tag: 0x06,
            revision: 0x40,
            payload: vec![16], // VIC 16 (1920x1080p60)
        };
        let view = block.view().unwrap();
        assert_eq!(
            view,
            DisplayIdDataBlockView::EnumeratedTiming {
                code_type: 1,
                code_size: 1,
                codes: vec![16],
            }
        );
        let encoded = view.to_data_block_with_tag(0x06).unwrap();
        assert_eq!(encoded.tag, 0x06);
        assert_eq!(encoded.revision, 0x40);
        assert_eq!(encoded.payload, vec![16]);
    }

    #[test]
    fn display_id_zero_padded_tail_is_treated_as_padding() {
        let mut block = EdidBlock::new_default();
        block.raw[0] = 0x70;
        block.raw[1] = 0x12;
        block.raw[2] = 32;
        block.raw[5..28].copy_from_slice(&[
            0x03, 0x01, 0x14, 0x19, 0x13, 0x01, 0x84, 0xFF, 0x09, 0xAF, 0x00, 0x2F, 0x00, 0x1F,
            0x00, 0x9F, 0x05, 0x77, 0x00, 0x02, 0x00, 0x05, 0x00,
        ]);
        // DisplayID carries its checksum at the end of the declared payload.
        let sum: u8 = block.raw[1..37]
            .iter()
            .fold(0u8, |acc, &byte| acc.wrapping_add(byte));
        block.raw[37] = 0u8.wrapping_sub(sum);

        let blocks = block
            .display_id_data_blocks()
            .expect("zero-padded tail must not fail parsing");
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].tag, 0x03);
        assert!(matches!(
            blocks[0].view().unwrap(),
            DisplayIdDataBlockView::DetailedTiming { .. }
        ));
    }

    #[test]
    fn display_id_single_zero_byte_tail_is_padding() {
        let mut block = EdidBlock::new_default();
        block.raw[0] = 0x70;
        block.raw[1] = 0x12;
        block.raw[2] = 24;
        block.raw[5..28].copy_from_slice(&[
            0x03, 0x01, 0x14, 0x19, 0x13, 0x01, 0x84, 0xFF, 0x09, 0xAF, 0x00, 0x2F, 0x00, 0x1F,
            0x00, 0x9F, 0x05, 0x77, 0x00, 0x02, 0x00, 0x05, 0x00,
        ]);
        // raw[28] is the single zero padding byte.
        let sum: u8 = block.raw[1..29]
            .iter()
            .fold(0u8, |acc, &byte| acc.wrapping_add(byte));
        block.raw[29] = 0u8.wrapping_sub(sum);

        let blocks = block
            .display_id_data_blocks()
            .expect("a single zero byte is padding");
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].tag, 0x03);
    }

    #[test]
    fn display_id_tiled_topology_roundtrip_geometry_and_rejection() {
        // Tag 0x28, 22-byte payload. 2x2 grid, tile at (1,0) (0-based), 1920x1080 tile,
        // vendor OUI, product 0x1234, serial 0xDEADBEEF.
        let payload = vec![
            0x00, // caps (multiple enclosures, no bevel)
            0x11, // num_h stored low nibble 1(->2), num_v stored low nibble 1(->2)
            0x10, // tile_h location high nibble 1, tile_v location low nibble 0
            0x00, // high bits all zero
            0x7F, 0x07, // width stored 1919 (0x077F) => 1920
            0x37, 0x04, // height stored 1079 => 1080
            0x00, // pixel multiplier
            0, 0, 0, 0, // bevels (not present, caps&0x40=0)
            0x03, 0x0C, 0x00, // vendor OUI
            0x34, 0x12, // product 0x1234
            0xEF, 0xBE, 0xAD, 0xDE, // serial 0xDEADBEEF
        ];
        assert_eq!(payload.len(), 22);
        let block = DisplayIdDataBlock {
            tag: 0x28,
            revision: 0,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::TiledDisplayTopology { topology } = &view else {
            panic!("expected TiledDisplayTopology view");
        };
        let topology: &DisplayIdTiledDisplayTopology = topology;
        assert_eq!(topology.tiles_h, 2);
        assert_eq!(topology.tiles_v, 2);
        assert_eq!(topology.tile_location_h, 1);
        assert_eq!(topology.tile_location_v, 0);
        assert_eq!(topology.tile_width, 1920);
        assert_eq!(topology.tile_height, 1080);
        assert!(topology.vendor_id_is_oui);
        assert_eq!(topology.vendor_id, [0x03, 0x0C, 0x00]);
        assert_eq!(topology.product_code, 0x1234);
        assert_eq!(topology.serial_number, 0xDEADBEEF);
        assert!(!topology.has_bevel_info());
        assert!(!topology.single_enclosure());

        // Lossless round-trip.
        assert_eq!(view.to_data_block().unwrap(), block);

        // Query from EdidBlock.
        let edid_block =
            EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&block))
                .unwrap();
        let topologies = edid_block.display_id_tiled_topologies().unwrap();
        assert_eq!(topologies.len(), 1);
        assert_eq!(topologies[0].tile_location_h, 1);

        // Rejection: tile location >= tile count.
        let bad_location = DisplayIdDataBlock {
            tag: 0x28,
            revision: 0,
            payload: {
                let mut p2 = payload.clone();
                p2[2] = 0x20; // tile_h location 2 (but 2 tiles)
                p2
            },
        };
        assert!(matches!(
            bad_location.view(),
            Err(ExtensionError::InvalidDisplayIdDynamicRange { .. })
        ));

        // Rejection: bevel multiplier set without bevel info.
        let bad_bevel = DisplayIdDataBlock {
            tag: 0x28,
            revision: 0,
            payload: {
                let mut p2 = payload.clone();
                p2[8] = 1; // pixel multiplier set, but caps&0x40=0
                p2
            },
        };
        assert!(matches!(
            bad_bevel.view(),
            Err(ExtensionError::InvalidDisplayIdDynamicRange { .. })
        ));
    }

    #[test]
    fn display_id_formula_and_enumerated_timing_roundtrip() {
        // Type IX formula timing (tag 0x24): 2 descriptors.
        let formula_payload = vec![
            0x02 | 0x10,
            0x7F,
            0x07,
            0x37,
            0x04,
            59, // CVT-RB, NTSC, 1920x1080 @60
            0x01 << 5,
            0xFF,
            0x0F,
            0x82,
            0x08,
            119, // CVT, 3D stereo, 3840x2160 @120
        ];
        let block = DisplayIdDataBlock {
            tag: 0x24,
            revision: 0,
            payload: formula_payload.clone(),
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::FormulaTiming { timings } = &view else {
            panic!("expected FormulaTiming view");
        };
        assert_eq!(timings.len(), 2);
        assert_eq!(timings[0].h_active, 1920);
        assert_eq!(timings[0].v_active, 1080);
        assert_eq!(timings[0].v_refresh_hz, 60);
        assert_eq!(timings[0].formula, 2);
        assert!(timings[0].ntsc_refresh);
        assert_eq!(timings[0].stereo_3d, 0);
        assert_eq!(timings[1].stereo_3d, 1);
        assert_eq!(timings[1].v_refresh_hz, 120);
        assert_eq!(view.to_data_block().unwrap(), block);

        // Type VIII enumerated timing (tag 0x23): 1-byte codes, CTA VIC (type 1).
        let enum_payload = vec![16, 97, 107];
        let enum_block = DisplayIdDataBlock {
            tag: 0x23,
            revision: 1 << 6,
            payload: enum_payload.clone(),
        };
        let enum_view = enum_block.view().unwrap();
        let DisplayIdDataBlockView::EnumeratedTiming {
            code_type,
            code_size,
            codes,
        } = &enum_view
        else {
            panic!("expected EnumeratedTiming view");
        };
        assert_eq!(*code_type, 1);
        assert_eq!(*code_size, 1);
        assert_eq!(*codes, vec![16, 97, 107]);
        assert_eq!(enum_view.to_data_block().unwrap(), enum_block);

        // Query from EdidBlock.
        let edid_block =
            EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&block))
                .unwrap();
        let formulas = edid_block.display_id_formula_timings().unwrap();
        assert_eq!(formulas.len(), 2);
        assert_eq!(formulas[0].h_active, 1920);
        let enum_edid =
            EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&enum_block))
                .unwrap();
        let enum_timings = enum_edid.display_id_enumerated_timings().unwrap();
        assert_eq!(enum_timings.len(), 3);
        assert_eq!(enum_timings[0].code_type, 1);
        assert_eq!(enum_timings[0].code, 16);

        // Rejection: formula timing with zero active region.
        let bad_formula = DisplayIdDataBlockView::FormulaTiming {
            timings: vec![DisplayIdFormulaTiming {
                h_active: 0,
                v_active: 1080,
                v_refresh_hz: 60,
                formula: 0,
                ntsc_refresh: false,
                stereo_3d: 0,
            }],
        };
        assert!(matches!(
            bad_formula.to_data_block_with_tag(0x24),
            Err(ExtensionWriteError::InvalidDisplayIdTimingField { .. })
        ));
    }

    #[test]
    fn display_id_type_x_roundtrip_queries_and_timing_expansion() {
        // Same payload as the SAME035 real-hardware fixture: three CVT-RB
        // descriptors at 240 Hz.
        let payload = vec![
            0x01, 0xff, 0x0e, 0x6f, 0x08, 0xef, //
            0x01, 0xff, 0x09, 0x9f, 0x05, 0xef, //
            0x01, 0x7f, 0x07, 0x37, 0x04, 0xef,
        ];
        let block = DisplayIdDataBlock {
            tag: 0x2A,
            revision: 0,
            payload,
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::TypeXTiming { timings } = &view else {
            panic!("expected TypeXTiming view");
        };
        assert_eq!(timings.len(), 3);
        assert_eq!(
            (
                timings[0].h_active,
                timings[0].v_active,
                timings[0].v_refresh_hz
            ),
            (3840, 2160, 240)
        );
        assert_eq!(timings[0].formula, 1);
        assert!(!timings[0].ntsc_refresh());
        let clocks: Vec<u32> = timings
            .iter()
            .map(|timing| timing.to_detailed_timing().unwrap().pixel_clock_khz)
            .collect();
        assert_eq!(clocks, [2_331_750, 1_056_750, 606_500]);
        assert_eq!(view.to_data_block().unwrap(), block);

        // 8-byte RB3 entry: early vsync, delta hblank 7, 7x20 µs extra vblank
        // over the 300 µs alternate base.
        let rb3_block = DisplayIdDataBlock {
            tag: 0x2A,
            revision: 0x20,
            payload: vec![0x1b, 0xff, 0x0e, 0x6f, 0x08, 0xef, 0xfc, 0x01],
        };
        let DisplayIdDataBlockView::TypeXTiming { timings } = rb3_block.view().unwrap() else {
            panic!("expected TypeXTiming view");
        };
        let timing = timings[0];
        assert_eq!(timing.rb3_h_blank(), Some(144));
        assert_eq!(timing.rb3_min_v_blank_us(), Some(440));
        let detailed = timing.to_detailed_timing().unwrap();
        assert_eq!(
            (detailed.h_front, detailed.h_sync, detailed.h_back),
            (8, 32, 104)
        );
        assert_eq!(
            (detailed.v_front, detailed.v_sync, detailed.v_back),
            (120, 8, 128)
        );
        assert_eq!(detailed.pixel_clock_khz, 2_310_083);
        assert_eq!(
            rb3_block.view().unwrap().to_data_block().unwrap(),
            rb3_block
        );

        // CVT-RB2 with the 1000/1001 video refresh variant.
        let rb2_block = DisplayIdDataBlock {
            tag: 0x2A,
            revision: 0,
            payload: vec![0x12, 0xff, 0x0e, 0x6f, 0x08, 0xef],
        };
        let DisplayIdDataBlockView::TypeXTiming { timings } = rb2_block.view().unwrap() else {
            panic!("expected TypeXTiming view");
        };
        let timing = timings[0];
        assert!(timing.ntsc_refresh());
        let detailed = timing.to_detailed_timing().unwrap();
        assert_eq!(detailed.pixel_clock_khz, 2_282_920);
        assert!((detailed.v_rate - 240.0 * 1000.0 / 1001.0).abs() < 1e-9);
        assert_eq!(
            rb2_block.view().unwrap().to_data_block().unwrap(),
            rb2_block
        );

        // A refresh above 256 Hz needs the 7-byte form.
        let high_refresh = DisplayIdDataBlock {
            tag: 0x2A,
            revision: 0x10,
            payload: vec![0x03, 0x7f, 0x07, 0x37, 0x04, 0x2b, 0x01],
        };
        let DisplayIdDataBlockView::TypeXTiming { timings } = high_refresh.view().unwrap() else {
            panic!("expected TypeXTiming view");
        };
        assert_eq!(timings[0].v_refresh_hz, 300);
        assert_eq!(
            high_refresh.view().unwrap().to_data_block().unwrap(),
            high_refresh
        );

        let edid_block =
            EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&block))
                .unwrap();
        assert_eq!(edid_block.display_id_type_x_timings().unwrap().len(), 3);

        // Reserved formulas and formula-specific flag mismatches do not expand.
        let mut invalid = timing;
        invalid.formula = 1;
        assert!(invalid.to_detailed_timing().is_none());
        invalid.formula = 0;
        assert!(invalid.to_detailed_timing().is_none());

        // Malformed descriptor size and non-multiple payloads are rejected.
        let bad_size = DisplayIdDataBlock {
            tag: 0x2A,
            revision: 0x30,
            payload: vec![0; 6],
        };
        assert!(matches!(
            bad_size.view(),
            Err(ExtensionError::InvalidDisplayIdTypeXDescriptorSize { size: 9 })
        ));
        let bad_length = DisplayIdDataBlock {
            tag: 0x2A,
            revision: 0,
            payload: vec![0; 7],
        };
        assert!(matches!(
            bad_length.view(),
            Err(ExtensionError::InvalidDisplayIdDataBlockLength {
                minimum: 6,
                multiple: 6,
                ..
            })
        ));

        let bad_active = DisplayIdDataBlockView::TypeXTiming {
            timings: vec![DisplayIdTypeXTiming {
                h_active: 0,
                v_active: 1080,
                v_refresh_hz: 60,
                formula: 1,
                vr_hb: false,
                early_vsync: false,
                ycbcr420: false,
                stereo_3d: DisplayIdStereo3d::Mono,
                delta_h_blank: 0,
                additional_v_blank: 0,
                alt_min_v_blank: false,
            }],
        };
        assert!(matches!(
            bad_active.to_data_block(),
            Err(ExtensionWriteError::InvalidDisplayIdTimingField {
                field: "h_active",
                ..
            })
        ));
    }

    #[test]
    fn display_id_adaptive_sync_and_container_id_roundtrip_and_queries() {
        // Real-hardware payload from Samsung SDC4206: two descriptors,
        // 30-120 Hz and 30-60 Hz, native panel range with both jitter flags.
        let payload = vec![
            0x27, 0x00, 0x1e, 0x77, 0x00, 0x00, //
            0x27, 0x00, 0x1e, 0x3b, 0x00, 0x00,
        ];
        let block = DisplayIdDataBlock {
            tag: 0x2B,
            revision: 0,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::AdaptiveSync { descriptors } = &view else {
            panic!("expected AdaptiveSync view");
        };
        assert_eq!(descriptors.len(), 2);
        assert!(descriptors[0].native_panel_range);
        assert_eq!(descriptors[0].average_v_total_mode, 1);
        assert!(descriptors[0].seamless_transition_supported);
        assert!(descriptors[0].increase_without_jitter_impact);
        assert!(descriptors[0].decrease_without_jitter_impact);
        assert_eq!(descriptors[0].min_refresh_hz, 30);
        assert_eq!(descriptors[0].max_refresh_hz, 120);
        assert_eq!(descriptors[0].max_duration_increase_us(), 0);
        assert_eq!(descriptors[0].max_duration_decrease_us(), 0);
        assert_eq!(descriptors[1].max_refresh_hz, 60);
        assert_eq!(view.to_data_block().unwrap(), block);

        let edid_block =
            EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&block))
                .unwrap();
        let queried = edid_block.display_id_adaptive_sync_descriptors().unwrap();
        assert_eq!(queried.len(), 2);
        assert_eq!(queried[0].min_refresh_hz, 30);
        assert_eq!(queried[0].max_refresh_hz, 120);

        // A seven-byte descriptor preserves the reserved tail and encodes the
        // size in the block revision's high nibble.
        let mut extended = descriptors[0].clone();
        extended.reserved = vec![0xAA];
        extended.max_duration_increase_units = 4;
        extended.max_duration_decrease_units = 8;
        let encoded = DisplayIdDataBlockView::AdaptiveSync {
            descriptors: vec![extended],
        }
        .to_data_block()
        .unwrap();
        assert_eq!(encoded.revision, 0x10);
        assert_eq!(encoded.payload.len(), 7);
        assert_eq!(encoded.payload[1], 4);
        assert_eq!(encoded.payload[5], 8);
        assert_eq!(encoded.payload[6], 0xAA);
        let DisplayIdDataBlockView::AdaptiveSync { descriptors } = encoded.view().unwrap() else {
            panic!("expected AdaptiveSync view");
        };
        assert_eq!(descriptors[0].max_duration_increase_us(), 1_000);
        assert_eq!(descriptors[0].max_duration_decrease_us(), 2_000);
        assert_eq!(descriptors[0].reserved, vec![0xAA]);

        // A max refresh above 255 Hz uses the upper two bits of byte 4.
        let mut high_rate = descriptors[0].clone();
        high_rate.reserved.clear();
        high_rate.max_refresh_hz = 300;
        let encoded = DisplayIdDataBlockView::AdaptiveSync {
            descriptors: vec![high_rate],
        }
        .to_data_block()
        .unwrap();
        assert_eq!(encoded.payload[3], 0x2B);
        assert_eq!(encoded.payload[4], 0x01);
        let DisplayIdDataBlockView::AdaptiveSync { descriptors } = encoded.view().unwrap() else {
            panic!("expected AdaptiveSync view");
        };
        assert_eq!(descriptors[0].max_refresh_hz, 300);

        let mut short_tail = descriptors[0].clone();
        short_tail.reserved.clear();
        let mut long_tail = descriptors[0].clone();
        long_tail.reserved = vec![0xAA];
        assert!(matches!(
            DisplayIdDataBlockView::AdaptiveSync {
                descriptors: vec![short_tail, long_tail],
            }
            .to_data_block(),
            Err(
                ExtensionWriteError::InvalidDisplayIdAdaptiveSyncTailLength {
                    length: 0,
                    expected: 1,
                }
            )
        ));

        // Rejections: wrong payload multiple and an invalid refresh range.
        let bad_length = DisplayIdDataBlock {
            tag: 0x2B,
            revision: 0,
            payload: vec![0; 7],
        };
        assert!(matches!(
            bad_length.view(),
            Err(ExtensionError::InvalidDisplayIdDataBlockLength {
                minimum: 6,
                multiple: 6,
                ..
            })
        ));
        let mut bad_range = payload;
        bad_range[2] = 121;
        assert!(matches!(
            DisplayIdDataBlock {
                tag: 0x2B,
                revision: 0,
                payload: bad_range,
            }
            .view(),
            Err(ExtensionError::InvalidDisplayIdAdaptiveSyncRange {
                min_refresh_hz: 121,
                max_refresh_hz: 120,
            })
        ));

        // ContainerID is exactly 16 bytes and round-trips losslessly.
        let container_payload = [
            0x14, 0x23, 0xAF, 0x27, 0xE7, 0x14, 0x40, 0x1B, 0xB5, 0xC5, 0xE4, 0xA9, 0x52, 0x7D,
            0x85, 0xC5,
        ];
        let container_block = DisplayIdDataBlock {
            tag: 0x29,
            revision: 0,
            payload: container_payload.to_vec(),
        };
        let view = container_block.view().unwrap();
        let DisplayIdDataBlockView::ContainerId { container } = &view else {
            panic!("expected ContainerId view");
        };
        assert_eq!(container.id, container_payload);
        assert_eq!(view.to_data_block().unwrap(), container_block);
        let edid_block = EdidBlock::from_display_id_data_blocks(
            0x20,
            2,
            0,
            std::slice::from_ref(&container_block),
        )
        .unwrap();
        assert_eq!(
            edid_block.display_id_container_ids().unwrap()[0].id,
            container_payload
        );
        let bad_container = DisplayIdDataBlock {
            tag: 0x29,
            revision: 0,
            payload: vec![0; 15],
        };
        assert!(matches!(
            bad_container.view(),
            Err(ExtensionError::InvalidDisplayIdContainerIdLength { length: 15 })
        ));
    }

    #[test]
    fn display_id_vesa_dmt_bitmap_roundtrip_and_queries() {
        // Real-hardware VESA DMT bitmap from the VSP0ACE fixture: DMT IDs
        // 0x1C, 0x23, 0x33, 0x3A, 0x45 (1280x800@60, 1280x1024@60,
        // 1600x1200@60, 1680x1050@60, 1920x1200@60).
        let payload = vec![0x00, 0x00, 0x00, 0x08, 0x04, 0x00, 0x04, 0x02, 0x10, 0x00];
        let block = DisplayIdDataBlock {
            tag: 0x07,
            revision: 0,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::VesaDmtTimings { timings } = &view else {
            panic!("expected VesaDmtTimings view");
        };
        assert_eq!(timings.ids(), vec![0x1C, 0x23, 0x33, 0x3A, 0x45]);
        assert!(timings.supports(0x1C));
        assert!(!timings.supports(0x1D));
        assert!(!timings.supports(0));
        assert_eq!(view.to_data_block().unwrap(), block);

        let built = DisplayIdVesaDmtTimings::from_ids(&[0x1C, 0x23]).unwrap();
        assert_eq!(built.ids(), vec![0x1C, 0x23]);
        assert_eq!(built.bitmap.len(), 10);
        assert!(matches!(
            DisplayIdVesaDmtTimings::from_ids(&[0]),
            Err(ExtensionWriteError::InvalidDisplayIdDmtId { id: 0 })
        ));
        assert!(matches!(
            DisplayIdVesaDmtTimings::from_ids(&[0x51]),
            Err(ExtensionWriteError::InvalidDisplayIdDmtId { id: 0x51 })
        ));
        assert!(matches!(
            DisplayIdDataBlockView::VesaDmtTimings {
                timings: DisplayIdVesaDmtTimings {
                    bitmap: vec![0; 11],
                    raw_tail: Vec::new(),
                },
            }
            .to_data_block(),
            Err(ExtensionWriteError::InvalidDisplayIdVesaDmtBitmapLength {
                length: 11,
                maximum: 10,
            })
        ));

        // Bytes beyond the ten-byte bitmap are preserved verbatim.
        let mut extended = payload;
        extended.extend_from_slice(&[0xAA, 0xBB]);
        let tailed = DisplayIdDataBlock {
            tag: 0x07,
            revision: 0,
            payload: extended.clone(),
        };
        let DisplayIdDataBlockView::VesaDmtTimings { timings } = tailed.view().unwrap() else {
            panic!("expected VesaDmtTimings view");
        };
        assert_eq!(timings.bitmap.len(), 10);
        assert_eq!(timings.raw_tail, vec![0xAA, 0xBB]);
        assert_eq!(
            DisplayIdDataBlockView::VesaDmtTimings { timings }
                .to_data_block()
                .unwrap()
                .payload,
            extended
        );
    }

    #[test]
    fn display_id_cta_vic_bitmap_roundtrip_and_queries() {
        let payload = vec![0x03, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80];
        let block = DisplayIdDataBlock {
            tag: 0x08,
            revision: 0,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::CtaVicTimings { timings } = &view else {
            panic!("expected CtaVicTimings view");
        };
        assert_eq!(timings.vics(), vec![1, 2, 16, 64]);
        assert!(timings.supports(1));
        assert!(!timings.supports(3));
        assert!(!timings.supports(0));
        assert!(!timings.supports(65));
        assert_eq!(view.to_data_block().unwrap(), block);

        let built = DisplayIdCtaVicTimings::from_vics(&[1, 64]).unwrap();
        assert_eq!(built.vics(), vec![1, 64]);
        assert_eq!(built.bitmap.len(), 8);
        assert!(matches!(
            DisplayIdCtaVicTimings::from_vics(&[0]),
            Err(ExtensionWriteError::InvalidDisplayIdVicCode { vic: 0 })
        ));
        assert!(matches!(
            DisplayIdCtaVicTimings::from_vics(&[65]),
            Err(ExtensionWriteError::InvalidDisplayIdVicCode { vic: 65 })
        ));
        assert!(matches!(
            DisplayIdDataBlockView::CtaVicTimings {
                timings: DisplayIdCtaVicTimings {
                    bitmap: vec![0; 9],
                    raw_tail: Vec::new(),
                },
            }
            .to_data_block(),
            Err(ExtensionWriteError::InvalidDisplayIdCtaVicBitmapLength {
                length: 9,
                maximum: 8,
            })
        ));

        // Bytes beyond the eight-byte bitmap are preserved verbatim.
        let mut extended = payload;
        extended.extend_from_slice(&[0xAA, 0xBB]);
        let tailed = DisplayIdDataBlock {
            tag: 0x08,
            revision: 0,
            payload: extended.clone(),
        };
        let did_block =
            EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&tailed))
                .unwrap();
        let bitmaps = did_block.display_id_cta_vic_timings().unwrap();
        assert_eq!(bitmaps.len(), 1);
        assert_eq!(bitmaps[0].bitmap, tailed.payload[..8].to_vec());
        assert_eq!(bitmaps[0].raw_tail, vec![0xAA, 0xBB]);
        assert_eq!(bitmaps[0].vics(), vec![1, 2, 16, 64]);
        let DisplayIdDataBlockView::CtaVicTimings { timings } = tailed.view().unwrap() else {
            panic!("expected CtaVicTimings view");
        };
        assert_eq!(
            DisplayIdDataBlockView::CtaVicTimings { timings }
                .to_data_block()
                .unwrap()
                .payload,
            extended
        );
    }

    #[test]
    fn display_id_brightness_luminance_range_roundtrip_and_errors() {
        // Real payload from Samsung SDC4206.
        let block = DisplayIdDataBlock {
            tag: 0x2E,
            revision: 0,
            payload: vec![0x18, 0x10, 0xD0, 0x5F, 0x4C, 0x64],
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::BrightnessLuminanceRange { range } = &view else {
            panic!("expected BrightnessLuminanceRange view");
        };
        assert_eq!(range.minimum_sdr_luminance, 0x1018);
        assert_eq!(range.maximum_suggested_sdr_luminance, 0x5FD0);
        assert_eq!(range.maximum_boost_sdr_luminance, 0x644C);
        let min = range.minimum_sdr_luminance_nits().unwrap();
        assert!((min - 0.000_499_725_34).abs() < 1e-9, "min = {min}");
        assert_eq!(range.maximum_suggested_sdr_luminance_nits(), Some(500.0));
        assert_eq!(range.maximum_boost_sdr_luminance_nits(), Some(1100.0));
        assert_eq!(view.to_data_block().unwrap(), block);
        assert_eq!(view.to_data_block_with_tag(0x2E).unwrap(), block);

        // Editing writes the three little-endian half-float values.
        let edited = DisplayIdBrightnessLuminanceRange {
            minimum_sdr_luminance: 0x3C00,           // 1.0
            maximum_suggested_sdr_luminance: 0x4000, // 2.0
            maximum_boost_sdr_luminance: 0x5640,     // 100.0
        };
        let encoded = DisplayIdDataBlockView::BrightnessLuminanceRange {
            range: edited.clone(),
        }
        .to_data_block()
        .unwrap();
        assert_eq!(encoded.tag, 0x2E);
        assert_eq!(encoded.revision, 0);
        assert_eq!(encoded.payload, vec![0x00, 0x3C, 0x00, 0x40, 0x40, 0x56]);
        let DisplayIdDataBlockView::BrightnessLuminanceRange { range: decoded } =
            encoded.view().unwrap()
        else {
            panic!("expected BrightnessLuminanceRange view");
        };
        assert_eq!(decoded, edited);
        assert_eq!(decoded.minimum_sdr_luminance_nits(), Some(1.0));
        assert_eq!(decoded.maximum_suggested_sdr_luminance_nits(), Some(2.0));
        assert_eq!(decoded.maximum_boost_sdr_luminance_nits(), Some(100.0));

        // Reserved and non-finite patterns round-trip verbatim.
        let reserved = DisplayIdBrightnessLuminanceRange {
            minimum_sdr_luminance: 0x8000,
            maximum_suggested_sdr_luminance: 0x7C00,
            maximum_boost_sdr_luminance: 0x7E00,
        };
        assert_eq!(reserved.minimum_sdr_luminance_nits(), None);
        assert_eq!(reserved.maximum_suggested_sdr_luminance_nits(), None);
        assert_eq!(reserved.maximum_boost_sdr_luminance_nits(), None);
        let encoded = DisplayIdDataBlockView::BrightnessLuminanceRange {
            range: reserved.clone(),
        }
        .to_data_block()
        .unwrap();
        let DisplayIdDataBlockView::BrightnessLuminanceRange { range: decoded } =
            encoded.view().unwrap()
        else {
            panic!("expected BrightnessLuminanceRange view");
        };
        assert_eq!(decoded, reserved);

        // Wrong payload lengths are rejected.
        for payload in [vec![], vec![0u8; 5], vec![0u8; 7]] {
            let length = payload.len();
            assert!(matches!(
                DisplayIdDataBlock {
                    tag: 0x2E,
                    revision: 0,
                    payload,
                }
                .view(),
                Err(ExtensionError::InvalidDisplayIdBrightnessLuminanceLength {
                    length: actual,
                }) if actual == length
            ));
        }

        // Accessor collects the block from a DisplayID extension.
        let did_block =
            EdidBlock::from_display_id_data_blocks(0x13, 3, 0, std::slice::from_ref(&block))
                .unwrap();
        let ranges = did_block.display_id_brightness_luminance_ranges().unwrap();
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0], *range);
    }

    #[test]
    fn display_id_color_characteristics_roundtrip_and_edit() {
        // Real payload from ASUS AUS25B5: rev 1, 3 primaries, 1 white point.
        let payload = vec![
            0x31, 0x55, 0x3A, 0x58, 0xF0, 0xE4, 0xA3, 0x60, 0x82, 0x0C, 0x01, 0x45, 0x54,
        ];
        let block = DisplayIdDataBlock {
            tag: 0x02,
            revision: 0x01,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::ColorCharacteristics { characteristics } = &view else {
            panic!("expected ColorCharacteristics view");
        };
        assert!(!characteristics.cie_1976);
        assert_eq!(characteristics.transfer_characteristics_id, 0);
        assert!(!characteristics.temporal_color);
        assert_eq!(
            characteristics.primaries,
            DisplayIdColorPrimaries::Coordinates(vec![
                DisplayIdColorPoint {
                    x: 0x0A55,
                    y: 0x0583
                },
                DisplayIdColorPoint {
                    x: 0x04F0,
                    y: 0x0A3E
                },
                DisplayIdColorPoint {
                    x: 0x0260,
                    y: 0x00C8
                },
            ])
        );
        assert_eq!(
            characteristics.white_points,
            vec![DisplayIdColorPoint {
                x: 0x0501,
                y: 0x0544
            }]
        );
        assert_eq!(characteristics.raw, payload);
        assert_eq!(view.to_data_block().unwrap(), block);
        assert_eq!(view.to_data_block_with_tag(0x02).unwrap(), block);

        // Trailing payload bytes survive a typed round-trip.
        let mut tailed = block.clone();
        tailed.payload.push(0xAA);
        assert_eq!(tailed.view().unwrap().to_data_block().unwrap(), tailed);

        // Editing fields updates revision flags and payload.
        let mut edited = characteristics.clone();
        edited.cie_1976 = true;
        edited.transfer_characteristics_id = 5;
        edited.temporal_color = true;
        edited.white_points.push(DisplayIdColorPoint {
            x: 0x0AAA,
            y: 0x0BBB,
        });
        let encoded = DisplayIdDataBlockView::ColorCharacteristics {
            characteristics: edited.clone(),
        }
        .to_data_block()
        .unwrap();
        assert_eq!(encoded.tag, 0x02);
        assert_eq!(encoded.revision, 0xA9);
        assert_eq!(
            encoded.payload,
            vec![
                0xB2, 0x55, 0x3A, 0x58, 0xF0, 0xE4, 0xA3, 0x60, 0x82, 0x0C, 0x01, 0x45, 0x54, 0xAA,
                0xBA, 0xBB
            ]
        );
        let DisplayIdDataBlockView::ColorCharacteristics {
            characteristics: decoded,
        } = encoded.view().unwrap()
        else {
            panic!("expected ColorCharacteristics view");
        };
        edited.raw = encoded.payload.clone();
        assert_eq!(decoded, edited);

        // Standard color space path (no explicit primaries) and CIE 1976 flag.
        let standard = DisplayIdDataBlock {
            tag: 0x02,
            revision: 0x99,
            payload: vec![0x80, 0x2A],
        };
        let DisplayIdDataBlockView::ColorCharacteristics {
            characteristics: standard_decoded,
        } = standard.view().unwrap()
        else {
            panic!("expected ColorCharacteristics view");
        };
        assert!(standard_decoded.cie_1976);
        assert_eq!(standard_decoded.transfer_characteristics_id, 3);
        assert!(standard_decoded.temporal_color);
        assert_eq!(
            standard_decoded.primaries,
            DisplayIdColorPrimaries::ColorSpace(DisplayIdColorSpace::Reserved(0x2A))
        );
        assert!(standard_decoded.white_points.is_empty());
        assert_eq!(standard.view().unwrap().to_data_block().unwrap(), standard);

        let p3 = DisplayIdDataBlock {
            tag: 0x02,
            revision: 0x01,
            payload: vec![0x00, 0x04],
        };
        let DisplayIdDataBlockView::ColorCharacteristics {
            characteristics: p3_decoded,
        } = p3.view().unwrap()
        else {
            panic!("expected ColorCharacteristics view");
        };
        assert_eq!(
            p3_decoded.primaries,
            DisplayIdColorPrimaries::ColorSpace(DisplayIdColorSpace::DciP3)
        );
        assert_eq!(p3.view().unwrap().to_data_block().unwrap(), p3);

        // Accessor collects Color Characteristics blocks from a DisplayID extension.
        let did_block =
            EdidBlock::from_display_id_data_blocks(0x13, 3, 0, std::slice::from_ref(&block))
                .unwrap();
        let items = did_block.display_id_color_characteristics().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0], *characteristics);
    }

    #[test]
    fn display_id_color_characteristics_errors() {
        let block = |payload: Vec<u8>| DisplayIdDataBlock {
            tag: 0x02,
            revision: 0x01,
            payload,
        };
        assert!(matches!(
            block(vec![]).view(),
            Err(ExtensionError::InvalidDisplayIdDataBlockLength {
                tag: 0x02,
                length: 0,
                minimum: 1,
                multiple: 0,
            })
        ));
        assert!(matches!(
            block(vec![0x00]).view(),
            Err(ExtensionError::InvalidDisplayIdDataBlockLength {
                tag: 0x02,
                length: 1,
                minimum: 2,
                multiple: 0,
            })
        ));
        assert!(matches!(
            block(vec![0x30, 0x00, 0x00]).view(),
            Err(ExtensionError::InvalidDisplayIdDataBlockLength {
                tag: 0x02,
                length: 3,
                minimum: 10,
                multiple: 0,
            })
        ));
        assert!(matches!(
            block(vec![0x01, 0x00, 0x00, 0x00]).view(),
            Err(ExtensionError::InvalidDisplayIdDataBlockLength {
                tag: 0x02,
                length: 4,
                minimum: 5,
                multiple: 0,
            })
        ));

        let base = DisplayIdColorCharacteristics {
            cie_1976: false,
            transfer_characteristics_id: 0,
            temporal_color: false,
            primaries: DisplayIdColorPrimaries::Coordinates(vec![DisplayIdColorPoint {
                x: 0x501,
                y: 0x544,
            }]),
            white_points: vec![],
            raw: vec![0x10, 0x01, 0x45, 0x54],
        };
        let encode = |characteristics: DisplayIdColorCharacteristics| {
            DisplayIdDataBlockView::ColorCharacteristics { characteristics }.to_data_block()
        };
        let mut bad = base.clone();
        bad.transfer_characteristics_id = 16;
        assert!(matches!(
            encode(bad),
            Err(
                ExtensionWriteError::InvalidDisplayIdColorCharacteristicsField {
                    field: "transfer_characteristics_id",
                    value: 16,
                    maximum: 15,
                }
            )
        ));
        let mut bad = base.clone();
        bad.primaries = DisplayIdColorPrimaries::Coordinates(vec![]);
        assert!(matches!(
            encode(bad),
            Err(
                ExtensionWriteError::InvalidDisplayIdColorCharacteristicsLayout {
                    reason: "custom primaries require at least one point",
                }
            )
        ));
        let mut bad = base.clone();
        bad.primaries =
            DisplayIdColorPrimaries::Coordinates(vec![DisplayIdColorPoint { x: 0, y: 0 }; 8]);
        assert!(matches!(
            encode(bad),
            Err(
                ExtensionWriteError::InvalidDisplayIdColorCharacteristicsField {
                    field: "primaries",
                    value: 8,
                    maximum: 7,
                }
            )
        ));
        let mut bad = base.clone();
        bad.white_points = vec![DisplayIdColorPoint { x: 0, y: 0 }; 16];
        assert!(matches!(
            encode(bad),
            Err(
                ExtensionWriteError::InvalidDisplayIdColorCharacteristicsField {
                    field: "white_points",
                    value: 16,
                    maximum: 15,
                }
            )
        ));
        let mut bad = base.clone();
        bad.white_points = vec![DisplayIdColorPoint { x: 0x1000, y: 0 }];
        assert!(matches!(
            encode(bad),
            Err(
                ExtensionWriteError::InvalidDisplayIdColorCharacteristicsField {
                    field: "color_point.x",
                    value: 4096,
                    maximum: 4095,
                }
            )
        ));
        let mut bad = base.clone();
        bad.white_points = vec![DisplayIdColorPoint { x: 0, y: 0x1000 }];
        assert!(matches!(
            encode(bad),
            Err(
                ExtensionWriteError::InvalidDisplayIdColorCharacteristicsField {
                    field: "color_point.y",
                    value: 4096,
                    maximum: 4095,
                }
            )
        ));
        let mut long = base;
        long.raw.extend_from_slice(&[0u8; 118]);
        assert!(matches!(
            encode(long),
            Err(ExtensionWriteError::DisplayIdPayloadTooLong {
                length: 122,
                maximum: 121,
            })
        ));
    }

    #[test]
    fn display_id_vendor_specific_preserves_oui_and_payload() {
        // Apple OUI 00-10-FA in DisplayID wire order, followed by a vendor
        // type/version header and opaque bytes.
        let payload = vec![0x00, 0x10, 0xFA, 0x01, 0x02, 0xAA, 0xBB];
        let block = DisplayIdDataBlock {
            tag: 0x7F,
            revision: 0x81,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::VendorSpecific { vendor } = &view else {
            panic!("expected VendorSpecific view");
        };
        assert_eq!(vendor.revision, 0x81);
        assert_eq!(vendor.oui, [0x00, 0x10, 0xFA]);
        assert_eq!(vendor.payload, vec![0x01, 0x02, 0xAA, 0xBB]);
        assert_eq!(view.to_data_block_with_tag(0x7F).unwrap(), block);
        let canonical = view.to_data_block().unwrap();
        assert_eq!(canonical.tag, 0x7E);
        assert_eq!(canonical.payload, payload);

        // An OUI-only payload is valid.
        let oui_only = DisplayIdDataBlock {
            tag: 0x7E,
            revision: 0,
            payload: vec![0x3A, 0x02, 0x92],
        };
        let DisplayIdDataBlockView::VendorSpecific { vendor } = oui_only.view().unwrap() else {
            panic!("expected VendorSpecific view");
        };
        assert_eq!(vendor.revision, 0);
        assert_eq!(vendor.oui, [0x3A, 0x02, 0x92]);
        assert!(vendor.payload.is_empty());

        let did_block =
            EdidBlock::from_display_id_data_blocks(0x13, 3, 0, std::slice::from_ref(&block))
                .unwrap();
        let vendors = did_block.display_id_vendor_specific().unwrap();
        assert_eq!(vendors.len(), 1);
        assert_eq!(vendors[0].oui, [0x00, 0x10, 0xFA]);
        assert_eq!(vendors[0].payload, vec![0x01, 0x02, 0xAA, 0xBB]);

        let short = DisplayIdDataBlock {
            tag: 0x7F,
            revision: 0,
            payload: vec![0x00, 0x10],
        };
        assert!(matches!(
            short.view(),
            Err(ExtensionError::InvalidDisplayIdDataBlockLength {
                tag: 0x7F,
                length: 2,
                minimum: 3,
                multiple: 0,
            })
        ));

        let too_long = DisplayIdDataBlockView::VendorSpecific {
            vendor: DisplayIdVendorSpecific {
                revision: 0,
                oui: [0x00, 0x10, 0xFA],
                payload: vec![0; 119],
            },
        };
        assert!(matches!(
            too_long.to_data_block(),
            Err(ExtensionWriteError::DisplayIdPayloadTooLong {
                length: 122,
                maximum: 121,
            })
        ));
    }

    #[test]
    fn display_id_display_device_data_roundtrip_and_validation() {
        // Synthetic golden: 13-byte Display Device Data Block.
        let payload = vec![
            0x15, // Active-matrix IPS
            0x04, // Direct-view reflective ambient; backlight controllable
            0xFF, 0x09, // 2560 native pixels
            0x3F, 0x0B, // 2880 native pixels
            0x4D, // aspect ratio 1.77
            0x51, // portrait, clockwise 90, upper-left, major-axis fast
            0x01, // RGB vertical stripes
            0x1E, 0x1C, // 0.30 mm x 0.28 mm pitch
            0x0A, // 10 bpc
            0x89, // white-to-black, 9 ms
        ];
        let block = DisplayIdDataBlock {
            tag: 0x0C,
            revision: 0,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::DisplayDeviceData { device } = &view else {
            panic!("expected DisplayDeviceData view");
        };
        assert_eq!(
            device.technology,
            DisplayIdDeviceTechnology::ActiveMatrixIps
        );
        assert_eq!(
            device.operating_mode,
            DisplayIdOperatingMode::DirectViewReflectiveAmbient
        );
        assert!(!device.backlight_switchable);
        assert!(device.backlight_controllable);
        assert_eq!(device.native_horizontal_pixels, 2560);
        assert_eq!(device.native_vertical_pixels, 2880);
        assert_eq!(device.aspect_ratio_x100, 177);
        assert_eq!(
            device.default_orientation,
            DisplayIdDefaultOrientation::Portrait
        );
        assert_eq!(
            device.rotation_capability,
            DisplayIdRotationCapability::Clockwise90
        );
        assert_eq!(
            device.zero_pixel_location,
            DisplayIdZeroPixelLocation::UpperLeft
        );
        assert_eq!(device.scan_direction, DisplayIdScanDirection::MajorAxisFast);
        assert_eq!(
            device.subpixel_layout,
            DisplayIdSubpixelLayout::RgbVerticalStripes
        );
        assert_eq!(device.horizontal_pitch_hundredths_mm, 30);
        assert_eq!(device.vertical_pitch_hundredths_mm, 28);
        assert_eq!(device.color_bit_depth, 10);
        assert_eq!(device.response_time_ms, 9);
        assert!(device.response_time_white_to_black);
        assert_eq!(view.to_data_block().unwrap(), block);

        let did_block =
            EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&block))
                .unwrap();
        let devices = did_block.display_id_display_device_data().unwrap();
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0], *device);

        for length in [12usize, 14, 26] {
            let bad = DisplayIdDataBlock {
                tag: 0x0C,
                revision: 0,
                payload: vec![0; length],
            };
            assert!(matches!(
                bad.view(),
                Err(ExtensionError::InvalidDisplayIdDisplayDeviceLength { length: actual })
                    if actual == length
            ));
        }

        // Reserved technology, operating mode, scan direction, and sub-pixel
        // layout values are preserved through decode and encode.
        let reserved = DisplayIdDataBlockView::DisplayDeviceData {
            device: DisplayIdDisplayDeviceData {
                technology: DisplayIdDeviceTechnology::Reserved(0x2F),
                operating_mode: DisplayIdOperatingMode::Reserved(0x0F),
                backlight_switchable: false,
                backlight_controllable: false,
                native_horizontal_pixels: 0,
                native_vertical_pixels: 0,
                aspect_ratio_x100: 100,
                default_orientation: DisplayIdDefaultOrientation::Undefined,
                rotation_capability: DisplayIdRotationCapability::EitherDirection,
                zero_pixel_location: DisplayIdZeroPixelLocation::LowerRight,
                scan_direction: DisplayIdScanDirection::Reserved,
                subpixel_layout: DisplayIdSubpixelLayout::Reserved(0x0D),
                horizontal_pitch_hundredths_mm: 0,
                vertical_pitch_hundredths_mm: 0,
                color_bit_depth: 0,
                response_time_ms: 0,
                response_time_white_to_black: false,
            },
        };
        let encoded = reserved.to_data_block().unwrap();
        assert_eq!(encoded.tag, 0x0C);
        assert_eq!(encoded.payload[0], 0x2F);
        assert_eq!(encoded.payload[1] >> 4, 0x0F);
        assert_eq!(encoded.payload[2..6], [0, 0, 0, 0]);
        assert_eq!(encoded.payload[7] & 0x03, 0x03);
        assert_eq!(encoded.payload[8], 0x0D);
        let DisplayIdDataBlockView::DisplayDeviceData { device } = encoded.view().unwrap() else {
            panic!("expected DisplayDeviceData view");
        };
        assert_eq!(device.technology, DisplayIdDeviceTechnology::Reserved(0x2F));
        assert_eq!(
            device.operating_mode,
            DisplayIdOperatingMode::Reserved(0x0F)
        );
        assert_eq!(
            device.subpixel_layout,
            DisplayIdSubpixelLayout::Reserved(0x0D)
        );

        assert_eq!(
            DisplayIdDeviceTechnology::from_byte(0x3A),
            DisplayIdDeviceTechnology::Electroluminescent
        );
        assert_eq!(
            DisplayIdDeviceTechnology::from_byte(0x4F),
            DisplayIdDeviceTechnology::InorganicLed
        );
        assert_eq!(
            DisplayIdDeviceTechnology::from_byte(0x55),
            DisplayIdDeviceTechnology::OrganicLed
        );
        assert_eq!(
            DisplayIdDeviceTechnology::from_byte(0x6F),
            DisplayIdDeviceTechnology::FieldEmission
        );
        assert_eq!(
            DisplayIdDeviceTechnology::from_byte(0x70),
            DisplayIdDeviceTechnology::Electrophoretic
        );
        assert_eq!(
            DisplayIdDeviceTechnology::from_byte(0x8F),
            DisplayIdDeviceTechnology::Electrochromic
        );
        assert_eq!(
            DisplayIdDeviceTechnology::from_byte(0x90),
            DisplayIdDeviceTechnology::Electromechanical
        );
        assert_eq!(
            DisplayIdDeviceTechnology::from_byte(0xA0),
            DisplayIdDeviceTechnology::Electrowetting
        );
        assert_eq!(
            DisplayIdDeviceTechnology::from_byte(0xF0),
            DisplayIdDeviceTechnology::Other
        );
        assert_eq!(
            DisplayIdDeviceTechnology::from_byte(0x2F),
            DisplayIdDeviceTechnology::Reserved(0x2F)
        );

        let mut extremes = device.clone();
        extremes.native_horizontal_pixels = 65_536;
        extremes.native_vertical_pixels = 0;
        let encoded = DisplayIdDataBlockView::DisplayDeviceData { device: extremes }
            .to_data_block()
            .unwrap();
        assert_eq!(encoded.payload[2..4], [0xFF, 0xFF]);
        assert_eq!(encoded.payload[4..6], [0, 0]);
        let DisplayIdDataBlockView::DisplayDeviceData { device } = encoded.view().unwrap() else {
            panic!("expected DisplayDeviceData view");
        };
        assert_eq!(device.native_horizontal_pixels, 65_536);
        assert_eq!(device.native_vertical_pixels, 0);

        let mut invalid = device.clone();
        invalid.native_horizontal_pixels = 65_537;
        assert!(matches!(
            DisplayIdDataBlockView::DisplayDeviceData { device: invalid }.to_data_block(),
            Err(ExtensionWriteError::InvalidDisplayIdDisplayDeviceField {
                field: "native_horizontal_pixels",
                value: 65_537,
                maximum: 65_536,
            })
        ));
        let mut invalid = device.clone();
        invalid.native_vertical_pixels = 65_537;
        assert!(matches!(
            DisplayIdDataBlockView::DisplayDeviceData { device: invalid }.to_data_block(),
            Err(ExtensionWriteError::InvalidDisplayIdDisplayDeviceField {
                field: "native_vertical_pixels",
                ..
            })
        ));
        let mut invalid = device.clone();
        invalid.aspect_ratio_x100 = 99;
        assert!(matches!(
            DisplayIdDataBlockView::DisplayDeviceData { device: invalid }.to_data_block(),
            Err(ExtensionWriteError::InvalidDisplayIdDisplayDeviceField {
                field: "aspect_ratio_x100",
                ..
            })
        ));
        let mut invalid = device.clone();
        invalid.color_bit_depth = 16;
        assert!(matches!(
            DisplayIdDataBlockView::DisplayDeviceData { device: invalid }.to_data_block(),
            Err(ExtensionWriteError::InvalidDisplayIdDisplayDeviceField {
                field: "color_bit_depth",
                ..
            })
        ));
        let mut invalid = device;
        invalid.response_time_ms = 128;
        assert!(matches!(
            DisplayIdDataBlockView::DisplayDeviceData { device: invalid }.to_data_block(),
            Err(ExtensionWriteError::InvalidDisplayIdDisplayDeviceField {
                field: "response_time_ms",
                ..
            })
        ));
    }

    #[test]
    fn display_id_interface_power_sequencing_roundtrip_and_validation() {
        let payload = vec![0x35, 0x2A, 0x0F, 0x0A, 0x14, 0x1E];
        let block = DisplayIdDataBlock {
            tag: 0x0D,
            revision: 0,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::InterfacePowerSequencing { sequencing } = &view else {
            panic!("expected InterfacePowerSequencing view");
        };
        assert_eq!(sequencing.t1_min_tenths_ms, 3);
        assert_eq!(sequencing.t1_max_units_2ms, 5);
        assert_eq!(sequencing.t2_max_units_2ms, 42);
        assert_eq!(sequencing.t3_max_units_2ms, 15);
        assert_eq!(sequencing.t4_min_units_10ms, 10);
        assert_eq!(sequencing.t5_min_units_10ms, 20);
        assert_eq!(sequencing.t6_min_units_10ms, 30);
        assert_eq!(sequencing.t1_min_us(), 300);
        assert_eq!(sequencing.t1_max_us(), 10_000);
        assert_eq!(sequencing.t2_max_us(), 84_000);
        assert_eq!(sequencing.t3_max_us(), 30_000);
        assert_eq!(sequencing.t4_min_us(), 100_000);
        assert_eq!(sequencing.t5_min_us(), 200_000);
        assert_eq!(sequencing.t6_min_us(), 300_000);
        assert_eq!(view.to_data_block().unwrap(), block);

        let did_block =
            EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&block))
                .unwrap();
        let sequences = did_block.display_id_interface_power_sequencing().unwrap();
        assert_eq!(sequences.len(), 1);
        assert_eq!(sequences[0], *sequencing);

        for length in [5usize, 7, 12] {
            let bad = DisplayIdDataBlock {
                tag: 0x0D,
                revision: 0,
                payload: vec![0; length],
            };
            assert!(matches!(
                bad.view(),
                Err(ExtensionError::InvalidDisplayIdPowerSequencingLength { length: actual })
                    if actual == length
            ));
        }

        let mut invalid = sequencing.clone();
        invalid.t1_min_tenths_ms = 16;
        assert!(matches!(
            DisplayIdDataBlockView::InterfacePowerSequencing {
                sequencing: invalid
            }
            .to_data_block(),
            Err(ExtensionWriteError::InvalidDisplayIdPowerSequencingField {
                field: "t1_min_tenths_ms",
                value: 16,
                maximum: 15,
            })
        ));
        let mut invalid = sequencing.clone();
        invalid.t2_max_units_2ms = 64;
        assert!(matches!(
            DisplayIdDataBlockView::InterfacePowerSequencing {
                sequencing: invalid
            }
            .to_data_block(),
            Err(ExtensionWriteError::InvalidDisplayIdPowerSequencingField {
                field: "t2_max_units_2ms",
                ..
            })
        ));
        let mut invalid = sequencing.clone();
        invalid.t4_min_units_10ms = 128;
        assert!(matches!(
            DisplayIdDataBlockView::InterfacePowerSequencing {
                sequencing: invalid
            }
            .to_data_block(),
            Err(ExtensionWriteError::InvalidDisplayIdPowerSequencingField {
                field: "t4_min_units_10ms",
                ..
            })
        ));
        let mut invalid = sequencing.clone();
        invalid.t6_min_units_10ms = 64;
        assert!(matches!(
            DisplayIdDataBlockView::InterfacePowerSequencing {
                sequencing: invalid
            }
            .to_data_block(),
            Err(ExtensionWriteError::InvalidDisplayIdPowerSequencingField {
                field: "t6_min_units_10ms",
                ..
            })
        ));
    }

    #[test]
    fn display_id_transfer_characteristics_roundtrip_and_validation() {
        fn encode(
            characteristics: DisplayIdTransferCharacteristics,
        ) -> Result<DisplayIdDataBlock, ExtensionWriteError> {
            DisplayIdDataBlockView::TransferCharacteristics { characteristics }.to_data_block()
        }

        // Sampled curve, identifier 3, first curve is white.
        let block = DisplayIdDataBlock {
            tag: 0x0E,
            revision: 0x31,
            payload: vec![0x80, 0x03, 0x00, 0x80],
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::TransferCharacteristics { characteristics } = &view else {
            panic!("expected TransferCharacteristics view");
        };
        assert_eq!(characteristics.identifier, 3);
        assert!(characteristics.first_curve_is_white);
        assert!(!characteristics.individual_response_curves);
        assert!(!characteristics.four_parameter_curves);
        assert_eq!(
            characteristics.curves,
            vec![DisplayIdTransferCurve::Sampled {
                deltas: vec![0x00, 0x80],
            }]
        );
        assert_eq!(view.to_data_block().unwrap(), block);

        let did_block =
            EdidBlock::from_display_id_data_blocks(0x13, 3, 0, std::slice::from_ref(&block))
                .unwrap();
        let read = did_block.display_id_transfer_characteristics().unwrap();
        assert_eq!(read.len(), 1);
        assert_eq!(read[0], *characteristics);

        // Two sampled curves.
        let multi = DisplayIdDataBlock {
            tag: 0x0E,
            revision: 0x01,
            payload: vec![0x40, 0x02, 0x00, 0x02, 0xFF],
        };
        let DisplayIdDataBlockView::TransferCharacteristics { characteristics } =
            multi.view().unwrap()
        else {
            panic!("expected TransferCharacteristics view");
        };
        assert!(characteristics.individual_response_curves);
        assert_eq!(
            characteristics.curves,
            vec![
                DisplayIdTransferCurve::Sampled { deltas: vec![0x00] },
                DisplayIdTransferCurve::Sampled { deltas: vec![0xFF] },
            ]
        );
        assert_eq!(
            DisplayIdDataBlockView::TransferCharacteristics { characteristics }
                .to_data_block()
                .unwrap(),
            multi
        );

        // Four-parameter curve: A0-A3 = 16, 32, 48, 64; gamma 1.50.
        let four = DisplayIdDataBlock {
            tag: 0x0E,
            revision: 0x01,
            payload: vec![0x20, 0x05, 0x10, 0x20, 0x30, 0x40, 0x32],
        };
        let DisplayIdDataBlockView::TransferCharacteristics { characteristics } =
            four.view().unwrap()
        else {
            panic!("expected TransferCharacteristics view");
        };
        assert!(characteristics.four_parameter_curves);
        assert_eq!(
            characteristics.curves,
            vec![DisplayIdTransferCurve::FourParameter {
                a0: 0x10,
                a1: 0x20,
                a2: 0x30,
                a3: 0x40,
                gamma_x100: 150,
            }]
        );
        assert_eq!(
            DisplayIdDataBlockView::TransferCharacteristics { characteristics }
                .to_data_block()
                .unwrap(),
            four
        );

        let empty = DisplayIdDataBlock {
            tag: 0x0E,
            revision: 0,
            payload: Vec::new(),
        };
        assert!(matches!(
            empty.view(),
            Err(ExtensionError::InvalidDisplayIdTransferCharacteristicsLength { length: 0 })
        ));
        for (payload, offset, reason) in [
            (vec![0x00, 0x00], 1, "sample count is zero"),
            (vec![0x00, 0x05, 0x01], 1, "curve exceeds payload"),
            (
                vec![0x20, 0x04, 0x01, 0x02, 0x03, 0x04],
                1,
                "four-parameter curve requires 5 samples",
            ),
            (vec![0x20, 0x05, 0x01], 1, "curve exceeds payload"),
        ] {
            let bad = DisplayIdDataBlock {
                tag: 0x0E,
                revision: 0,
                payload,
            };
            assert!(matches!(
                bad.view(),
                Err(ExtensionError::InvalidDisplayIdTransferCurve {
                    offset: actual_offset,
                    reason: actual_reason,
                }) if actual_offset == offset && actual_reason == reason
            ));
        }

        let mut characteristics = DisplayIdTransferCharacteristics {
            identifier: 16,
            first_curve_is_white: false,
            individual_response_curves: false,
            four_parameter_curves: false,
            curves: Vec::new(),
        };
        assert!(matches!(
            encode(characteristics.clone()),
            Err(
                ExtensionWriteError::InvalidDisplayIdTransferCharacteristicsField {
                    field: "identifier",
                    value: 16,
                    maximum: 15,
                }
            )
        ));
        characteristics.identifier = 0;
        characteristics.curves = vec![DisplayIdTransferCurve::FourParameter {
            a0: 1,
            a1: 2,
            a2: 3,
            a3: 4,
            gamma_x100: 100,
        }];
        assert!(matches!(
            encode(characteristics.clone()),
            Err(ExtensionWriteError::InvalidDisplayIdTransferCurve {
                index: 0,
                reason: "sampled encoding cannot represent four-parameter curves",
            })
        ));
        characteristics.four_parameter_curves = true;
        characteristics.curves = vec![DisplayIdTransferCurve::FourParameter {
            a0: 1,
            a1: 2,
            a2: 3,
            a3: 4,
            gamma_x100: 99,
        }];
        assert!(matches!(
            encode(characteristics.clone()),
            Err(
                ExtensionWriteError::InvalidDisplayIdTransferCharacteristicsField {
                    field: "gamma_x100",
                    value: 99,
                    maximum: 355,
                }
            )
        ));
        characteristics.curves = vec![DisplayIdTransferCurve::FourParameter {
            a0: 1,
            a1: 2,
            a2: 3,
            a3: 4,
            gamma_x100: 356,
        }];
        assert!(matches!(
            encode(characteristics.clone()),
            Err(
                ExtensionWriteError::InvalidDisplayIdTransferCharacteristicsField {
                    field: "gamma_x100",
                    value: 356,
                    ..
                }
            )
        ));
        characteristics.four_parameter_curves = false;
        characteristics.curves = vec![DisplayIdTransferCurve::Sampled {
            deltas: vec![0; 255],
        }];
        assert!(matches!(
            encode(characteristics.clone()),
            Err(ExtensionWriteError::InvalidDisplayIdTransferCurve {
                index: 0,
                reason: "sampled curve has more than 254 deltas",
            })
        ));
        characteristics.four_parameter_curves = true;
        assert!(matches!(
            encode(characteristics),
            Err(ExtensionWriteError::InvalidDisplayIdTransferCurve {
                index: 0,
                reason: "four-parameter flag requires four-parameter curves",
            })
        ));
    }

    #[test]
    fn display_id_display_interface_roundtrip_and_validation() {
        fn encode(
            interface: DisplayIdDisplayInterface,
        ) -> Result<DisplayIdDataBlock, ExtensionWriteError> {
            DisplayIdDataBlockView::DisplayInterface { interface }.to_data_block()
        }

        // Real-hardware layout: DisplayPort, 4 links, version 1.4, 8/10/12 bpc,
        // HDCP 2.0, down spread 0.5%.
        let payload = vec![0xA4, 0x14, 0x0E, 0x0E, 0x07, 0x01, 0x20, 0x45, 0x00, 0x00];
        let block = DisplayIdDataBlock {
            tag: 0x0F,
            revision: 0,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::DisplayInterface { interface } = &view else {
            panic!("expected DisplayInterface view");
        };
        assert_eq!(
            interface.interface_type,
            DisplayIdInterfaceType::DisplayPort
        );
        assert_eq!(interface.link_count, 4);
        assert_eq!(interface.standard_version_major, 1);
        assert_eq!(interface.standard_version_minor, 4);
        assert!(interface.supports_rgb_bpc(8));
        assert!(interface.supports_rgb_bpc(10));
        assert!(interface.supports_rgb_bpc(12));
        assert!(!interface.supports_rgb_bpc(6));
        assert!(!interface.supports_rgb_bpc(14));
        assert!(interface.supports_ycbcr444_bpc(12));
        assert!(interface.supports_ycbcr422_bpc(8));
        assert!(interface.supports_ycbcr422_bpc(12));
        assert!(!interface.supports_ycbcr422_bpc(6));
        assert_eq!(
            interface.content_protection,
            DisplayIdContentProtection::Hdcp
        );
        assert_eq!(interface.content_protection_version_major, 2);
        assert_eq!(interface.content_protection_version_minor, 0);
        assert_eq!(interface.spread_spectrum, DisplayIdSpreadSpectrum::Down);
        assert_eq!(interface.spread_spectrum_tenths_percent, 5);
        assert_eq!(interface.raw, payload);
        assert_eq!(view.to_data_block().unwrap(), block);
        let decoded = interface.clone();

        let did_block =
            EdidBlock::from_display_id_data_blocks(0x13, 3, 0, std::slice::from_ref(&block))
                .unwrap();
        let interfaces = did_block.display_id_display_interfaces().unwrap();
        assert_eq!(interfaces.len(), 1);
        assert_eq!(interfaces[0], decoded);
        assert!(
            did_block
                .display_id_interface_features()
                .unwrap()
                .is_empty()
        );

        // Analog interface subtype uses the low nibble; link_count stays zero.
        let analog = DisplayIdDataBlock {
            tag: 0x0F,
            revision: 0,
            payload: vec![0x02, 0x11, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        };
        let DisplayIdDataBlockView::DisplayInterface { interface } = analog.view().unwrap() else {
            panic!("expected DisplayInterface view");
        };
        assert_eq!(
            interface.interface_type,
            DisplayIdInterfaceType::Analog(DisplayIdAnalogInterfaceType::NaviD)
        );
        assert_eq!(interface.link_count, 0);
        assert_eq!(
            DisplayIdDataBlockView::DisplayInterface { interface }
                .to_data_block()
                .unwrap(),
            analog
        );

        // LVDS bytes 8-9 are preserved verbatim.
        let lvds = DisplayIdDataBlock {
            tag: 0x0F,
            revision: 0,
            payload: vec![0x13, 0x12, 0x06, 0x0E, 0x07, 0x00, 0x00, 0x00, 0x1F, 0x05],
        };
        let DisplayIdDataBlockView::DisplayInterface { interface } = lvds.view().unwrap() else {
            panic!("expected DisplayInterface view");
        };
        assert_eq!(interface.interface_type, DisplayIdInterfaceType::Lvds);
        assert_eq!(interface.link_count, 3);
        assert_eq!(
            DisplayIdDataBlockView::DisplayInterface { interface }
                .to_data_block()
                .unwrap(),
            lvds
        );

        // The 2.0 features view must no longer encode under tag 0x0F.
        let features = DisplayIdDataBlockView::InterfaceFeatures {
            features: DisplayIdInterfaceFeatures {
                color_depth_rgb: 0,
                color_depth_ycbcr444: 0,
                color_depth_ycbcr422: 0,
                color_depth_ycbcr420: 0,
                min_ycbcr420_pixel_rate: 0,
                audio_flags: 0,
                colorspace_eotf_1: 0,
                colorspace_eotf_2: 0,
                additional_colorspace_count: 0,
                raw: vec![0; 9],
            },
        };
        assert!(matches!(
            features.to_data_block_with_tag(0x0F),
            Err(ExtensionWriteError::InvalidDisplayIdTag { tag: 0x0F })
        ));

        for length in [9usize, 11, 16] {
            let bad = DisplayIdDataBlock {
                tag: 0x0F,
                revision: 0,
                payload: vec![0; length],
            };
            assert!(matches!(
                bad.view(),
                Err(ExtensionError::InvalidDisplayIdDisplayInterfaceLength { length: actual })
                    if actual == length
            ));
        }

        let mut invalid = decoded.clone();
        invalid.link_count = 16;
        assert!(matches!(
            encode(invalid),
            Err(ExtensionWriteError::InvalidDisplayIdDisplayInterfaceField {
                field: "link_count",
                value: 16,
                maximum: 15,
            })
        ));
        let mut invalid = decoded.clone();
        invalid.standard_version_major = 16;
        assert!(matches!(
            encode(invalid),
            Err(ExtensionWriteError::InvalidDisplayIdDisplayInterfaceField {
                field: "standard_version_major",
                ..
            })
        ));
        let mut invalid = decoded;
        invalid.spread_spectrum_tenths_percent = 16;
        assert!(matches!(
            encode(invalid),
            Err(ExtensionWriteError::InvalidDisplayIdDisplayInterfaceField {
                field: "spread_spectrum_tenths_percent",
                ..
            })
        ));
    }

    #[test]
    fn cta_vtdb_type7_and_type_x_roundtrip_and_queries() {
        // Real-hardware CTA DisplayID Type VII VTDB from the Mi fixture.
        let type7_payload = vec![
            0x22, 0x02, 0xff, 0xaf, 0x16, 0x04, 0xff, 0x0e, 0x7f, 0x01, 0x2f, 0x80, 0x1f, 0x00,
            0x6f, 0x08, 0x27, 0x00, 0x02, 0x00, 0x04, 0x00,
        ];
        let type7 = CtaDataBlock {
            tag: 7,
            payload: type7_payload.clone(),
        };
        let view = type7.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType7 { timing, extra }) =
            &view
        else {
            panic!("expected VtdbType7 view");
        };
        assert_eq!(timing.pixel_clock_khz, 1_486_848);
        assert_eq!((timing.h_active, timing.v_active), (3840, 2160));
        assert_eq!(
            (timing.h_sync_offset, timing.h_sync_width, timing.h_blank),
            (48, 32, 384)
        );
        assert_eq!(
            (timing.v_sync_offset, timing.v_sync_width, timing.v_blank),
            (3, 5, 40)
        );
        assert!(extra.is_empty());
        assert_eq!(view.to_data_block().unwrap(), type7);

        // Real-hardware CTA DisplayID Type X VTDB: three CVT-RB timings.
        let type_x_payload = vec![
            0x2A, 0x00, 0x01, 0xff, 0x0e, 0x6f, 0x08, 0x8f, 0x01, 0xff, 0x09, 0x9f, 0x05, 0x9f,
            0x01, 0xff, 0x09, 0x9f, 0x05, 0x8f,
        ];
        let type_x = CtaDataBlock {
            tag: 7,
            payload: type_x_payload.clone(),
        };
        let view = type_x.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbTypeX { timings }) = &view
        else {
            panic!("expected VtdbTypeX view");
        };
        assert_eq!(timings.len(), 3);
        assert_eq!(
            (
                timings[0].h_active,
                timings[0].v_active,
                timings[0].v_refresh_hz
            ),
            (3840, 2160, 144)
        );
        assert_eq!(
            (
                timings[1].h_active,
                timings[1].v_active,
                timings[1].v_refresh_hz
            ),
            (2560, 1440, 160)
        );
        assert_eq!(view.to_data_block().unwrap(), type_x);

        let edid_block =
            EdidBlock::from_cta_data_blocks(3, &[type7.clone(), type_x.clone()]).unwrap();
        assert_eq!(edid_block.cta_vtdb_type7_timings().unwrap().len(), 1);
        assert_eq!(edid_block.cta_vtdb_type_x_timings().unwrap().len(), 3);

        // Type VII descriptor tail bytes are preserved.
        let mut with_extra = type7_payload.clone();
        with_extra[1] = 0x22;
        with_extra.extend_from_slice(&[0xAA, 0xBB]);
        let with_extra = CtaDataBlock {
            tag: 7,
            payload: with_extra,
        };
        let view = with_extra.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType7 { extra, .. }) = &view
        else {
            panic!("expected VtdbType7 view");
        };
        assert_eq!(extra, &[0xAA, 0xBB]);
        assert_eq!(view.to_data_block().unwrap(), with_extra);

        // Type X rejects a payload that is not a multiple of its descriptor size.
        let bad_type_x = CtaDataBlock {
            tag: 7,
            payload: vec![0x2A, 0x00, 0x01, 0xff, 0x0e, 0x6f, 0x08, 0x8f, 0x00],
        };
        assert!(matches!(
            bad_type_x.view(),
            Err(ExtensionError::InvalidCtaVtdbLength {
                extended_tag: 0x2A,
                ..
            })
        ));

        // Type VII requires at least the descriptor byte and a 20-byte timing.
        let truncated = CtaDataBlock {
            tag: 7,
            payload: vec![0x22, 0x02, 0x00],
        };
        assert!(matches!(
            truncated.view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x22,
                minimum: 22,
                ..
            })
        ));
        let mut declared_tail = type7_payload;
        declared_tail[1] = 0x12;
        let declared_tail = CtaDataBlock {
            tag: 7,
            payload: declared_tail,
        };
        assert!(matches!(
            declared_tail.view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x22,
                minimum: 23,
                ..
            })
        ));
    }

    #[test]
    fn cta_dynamic_hdr_metadata_roundtrip_and_rejection() {
        // Build an HDR Dynamic Metadata block: a versioned type 1, an SL-HDR type 2,
        // and an unknown type. Each entry is [type_len][type_lo][type_hi][data...].
        let payload = vec![
            0x07, // entry 1: type 1, type_len 3 => [3, 1,0, 0x13]
            3, 0x01, 0x00, 0x13, // entry 2: type 2, type_len 4 => [4, 2,0, 0x52, 0x00]
            4, 0x02, 0x00, 0x52, 0x00,
            // entry 3: unknown type 0xCDAB, type_len 4 => [4, 0xAB,0xCD, 0xDE,0xAD]
            4, 0xAB, 0xCD, 0xDE, 0xAD,
        ];
        let block = CtaDataBlock {
            tag: 7,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdrDynamicMetadata {
            entries,
            raw,
        }) = &view
        else {
            panic!("expected HdrDynamicMetadata view");
        };
        assert_eq!(raw, &payload);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].metadata_type, 1);
        assert_eq!(entries[0].version(), Some(3));
        assert!(!entries[0].sl_hdr1());
        assert_eq!(entries[1].metadata_type, 2);
        assert_eq!(entries[1].version(), Some(2));
        assert!(entries[1].sl_hdr1());
        assert!(!entries[1].sl_hdr2());
        assert!(entries[1].sl_hdr3());
        assert_eq!(entries[2].metadata_type, 0xCDAB);
        assert_eq!(entries[2].version(), None);
        assert_eq!(entries[2].data, vec![0xDE, 0xAD]);

        // Lossless round-trip.
        assert_eq!(view.to_data_block().unwrap(), block);

        // Rejection: truncated entry (declared length exceeds payload).
        let truncated = CtaDataBlock {
            tag: 7,
            payload: vec![0x07, 10, 0x01, 0x00, 0x11],
        };
        assert!(matches!(
            truncated.view(),
            Err(ExtensionError::TruncatedDynamicHdrMetadataEntry { index: 0, .. })
        ));

        // Rejection: type_len < 2.
        let bad_len = CtaDataBlock {
            tag: 7,
            payload: vec![0x07, 1, 0x01, 0x00],
        };
        assert!(matches!(
            bad_len.view(),
            Err(ExtensionError::InvalidDynamicHdrMetadataLength {
                index: 0,
                length: 1
            })
        ));
    }

    #[test]
    fn display_id_product_identification_roundtrip_fields_and_rejection() {
        // 2.x layout (tag 0x20): IEEE OUI vendor.
        let payload_2x = vec![
            0x03, 0x0C, 0x00, // OUI (little-endian 0x000C03)
            0xAA, 0xBB, // product code 0xBBAA
            0x78, 0x56, 0x34, 0x12, // serial 0x12345678
            42,   // week
            24,   // year stored = 2024 - 2000
            5,    // name len
            b'O', b'U', b'I', b'4', b'2',
        ];
        let block_2x = DisplayIdDataBlock {
            tag: 0x20,
            revision: 0,
            payload: payload_2x.clone(),
        };
        let view_2x = block_2x.view().unwrap();
        let DisplayIdDataBlockView::ProductIdentification { product } = &view_2x else {
            panic!("expected ProductIdentification view");
        };
        assert!(product.vendor_id_is_oui);
        assert_eq!(product.vendor_id, [0x03, 0x0C, 0x00]);
        assert_eq!(product.product_code, 0xBBAA);
        assert_eq!(product.serial_number, 0x12345678);
        assert_eq!(product.week_of_manufacture, 42);
        assert_eq!(product.year, 2024);
        assert_eq!(product.product_name, b"OUI42");
        assert!(!product.is_model_year());
        // Lossless round-trip
        assert_eq!(view_2x.to_data_block_with_tag(0x20).unwrap(), block_2x);

        // 1.x layout (tag 0x00): character vendor ID, no serial, empty name.
        let payload_1x = vec![
            b'A', b'U', b'P', // vendor chars
            0x05, 0x00, // product code 5
            0, 0, 0, 0,  // no serial
            0,  // no week
            20, // year stored = 2020
            0,  // empty name
        ];
        let block_1x = DisplayIdDataBlock {
            tag: 0x00,
            revision: 0,
            payload: payload_1x.clone(),
        };
        let view_1x = block_1x.view().unwrap();
        let DisplayIdDataBlockView::ProductIdentification { product } = &view_1x else {
            panic!("expected ProductIdentification view");
        };
        assert!(!product.vendor_id_is_oui);
        assert_eq!(product.vendor_id, [b'A', b'U', b'P']);
        assert_eq!(product.product_code, 5);
        assert_eq!(product.serial_number, 0);
        assert_eq!(product.year, 2020);
        assert!(product.product_name.is_empty());
        assert_eq!(view_1x.to_data_block_with_tag(0x00).unwrap(), block_1x);

        // Non-UTF-8 product name is preserved exactly.
        let non_utf8 = DisplayIdDataBlockView::ProductIdentification {
            product: DisplayIdProductIdentification {
                vendor_id: [0x01, 0x02, 0x03],
                vendor_id_is_oui: true,
                product_code: 7,
                serial_number: 0,
                week_of_manufacture: 0xFF,
                year: 2020,
                product_name: vec![0xFF, 0xFE, 0x00, 0x41],
                raw: vec![],
            },
        };
        let encoded = non_utf8.to_data_block().unwrap();
        let decoded = encoded.view().unwrap();
        let DisplayIdDataBlockView::ProductIdentification { product } = decoded else {
            panic!("expected ProductIdentification view");
        };
        assert_eq!(product.product_name, vec![0xFF, 0xFE, 0x00, 0x41]);
        assert!(product.product_name_str().is_none());
        assert!(product.is_model_year());

        // Query from EdidBlock.
        let edid_block =
            EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&block_2x))
                .unwrap();
        let products = edid_block.display_id_product_identifications().unwrap();
        assert_eq!(products.len(), 1);
        assert_eq!(products[0].product_code, 0xBBAA);

        // Rejection: year outside 2000..=2255.
        let invalid_year = DisplayIdDataBlockView::ProductIdentification {
            product: DisplayIdProductIdentification {
                vendor_id: [0; 3],
                vendor_id_is_oui: false,
                product_code: 0,
                serial_number: 0,
                week_of_manufacture: 0,
                year: 1999,
                product_name: vec![],
                raw: vec![],
            },
        };
        assert!(matches!(
            invalid_year.to_data_block_with_tag(0x00),
            Err(ExtensionWriteError::InvalidDisplayIdProductField {
                field: "year",
                value: 1999,
                maximum: 2255
            })
        ));
    }

    #[test]
    fn display_id_interface_features_roundtrip_query_and_rejection() {
        // Tag 0x26 payload (9 bytes):
        // rgb: 8bpc + 10bpc (0b0011 -> bits 1,2)
        // ycbcr444: 8bpc (0b0001 -> bit 0)
        // ycbcr422: 10bpc (0b0010 -> bit 1)
        // ycbcr420: 12bpc (0b0100 -> bit 2)
        // min_ycbcr420_pixel_rate: 4 (74.25*4 = 297 MP/s)
        // audio_flags: 0xE0 (32/44.1/48 kHz)
        // colorspace_eotf_1: BT.2020 + ST2084 (bit 6) | BT.709 (bit 2) = 0x44
        // colorspace_eotf_2: reserved 0
        // additional_colorspace_count: 2
        let payload = vec![
            0b0000_0110,
            0b0000_0001,
            0b0000_0010,
            0b0000_0100,
            4,
            0xE0,
            0x44,
            0,
            2,
        ];
        let block = DisplayIdDataBlock {
            tag: 0x26,
            revision: 0,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::InterfaceFeatures { features } = &view else {
            panic!("expected InterfaceFeatures view");
        };
        assert!(features.supports_rgb_bpc(8));
        assert!(features.supports_rgb_bpc(10));
        assert!(!features.supports_rgb_bpc(12));
        assert!(features.supports_ycbcr444_bpc(8));
        assert!(features.supports_ycbcr422_bpc(10));
        assert!(features.supports_ycbcr420_bpc(12));
        assert!(features.supports_bt2020_st2084());
        assert!(features.supports_bt709());
        assert_eq!(features.min_ycbcr420_pixel_rate, 4);
        assert_eq!(features.additional_colorspace_count, 2);
        assert_eq!(features.raw, payload);

        // Lossless round-trip
        let encoded = view.to_data_block().unwrap();
        assert_eq!(encoded, block);

        // Query from EdidBlock
        let edid_block =
            EdidBlock::from_display_id_data_blocks(0x20, 2, 0, std::slice::from_ref(&block))
                .unwrap();
        let features_list = edid_block.display_id_interface_features().unwrap();
        assert_eq!(features_list.len(), 1);
        assert!(features_list[0].supports_bt2020_st2084());

        // Mutation
        let mut features: DisplayIdInterfaceFeatures = features.clone();
        features.color_depth_rgb = 0b0111_1111; // all BPC
        let modified_view = DisplayIdDataBlockView::InterfaceFeatures { features };
        let modified_block = modified_view.to_data_block().unwrap();
        assert_eq!(modified_block.payload[0], 0b0111_1111);

        // Rejection: additional_colorspace_count > 7
        let invalid = DisplayIdDataBlock {
            tag: 0x26,
            revision: 0,
            payload: vec![0, 0, 0, 0, 0, 0, 0, 0, 8],
        };
        assert!(matches!(
            invalid.view(),
            Err(ExtensionError::InvalidDisplayIdFeatureField {
                field: "additional_colorspace_count",
                value: 8,
                maximum: 7
            })
        ));
    }

    #[test]
    fn typed_cta_views_reject_invalid_payload_shapes() {
        let invalid_audio = CtaDataBlock {
            tag: 1,
            payload: vec![0x09, 0x07],
        };
        assert!(matches!(
            invalid_audio.view(),
            Err(ExtensionError::InvalidAudioDataBlockLength { length: 2 })
        ));

        let invalid_video = CtaDataBlock {
            tag: 2,
            payload: vec![0x00],
        };
        assert!(matches!(
            invalid_video.view(),
            Err(ExtensionError::InvalidVideoCode { index: 0 })
        ));

        let invalid_hdr = CtaDataBlock {
            tag: 7,
            payload: vec![0x06, 0x07],
        };
        assert!(matches!(
            invalid_hdr.view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x06,
                length: 2,
                minimum: 3,
            })
        ));

        let empty_audio = CtaDataBlock {
            tag: 1,
            payload: Vec::new(),
        };
        assert!(matches!(
            empty_audio.view(),
            Err(ExtensionError::InvalidAudioDataBlockLength { length: 0 })
        ));

        let empty_video = CtaDataBlock {
            tag: 2,
            payload: Vec::new(),
        };
        assert!(matches!(
            empty_video.view(),
            Err(ExtensionError::InvalidVideoDataBlockLength { length: 0 })
        ));
    }

    #[test]
    fn rejects_empty_extended_data_block_payload() {
        let block = CtaDataBlock {
            tag: 7,
            payload: Vec::new(),
        };
        assert!(matches!(
            block.view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0,
                length: 0,
                minimum: 1,
            })
        ));
    }

    #[test]
    fn reads_displayid_header_and_typed_detailed_timing() {
        let mut block = EdidBlock::new_default();
        block.raw[0] = 0x70;
        block.raw[1] = 0x20;
        block.raw[2] = 23;
        block.raw[3] = 2;
        block.raw[4] = 0;
        block.raw[5..8].copy_from_slice(&[0x22, 1, 20]);
        let timing = &mut block.raw[8..28];
        timing[0..3].copy_from_slice(&59_999u32.to_le_bytes()[..3]);
        timing[3] = 0x80;
        timing[4..6].copy_from_slice(&1919u16.to_le_bytes());
        timing[6..8].copy_from_slice(&279u16.to_le_bytes());
        timing[8..10].copy_from_slice(&(87u16 | 0x8000).to_le_bytes());
        timing[10..12].copy_from_slice(&43u16.to_le_bytes());
        timing[12..14].copy_from_slice(&1079u16.to_le_bytes());
        timing[14..16].copy_from_slice(&44u16.to_le_bytes());
        timing[16..18].copy_from_slice(&(4u16 | 0x8000).to_le_bytes());
        timing[18..20].copy_from_slice(&5u16.to_le_bytes());
        block.raw[28] = block.raw[1..28]
            .iter()
            .fold(0u8, |sum, &byte| sum.wrapping_sub(byte));
        block.update_checksum();

        assert_eq!(
            block.display_id_header().unwrap(),
            DisplayIdHeader {
                revision: 0x20,
                payload_length: 23,
                product_type_or_primary_use: 2,
                extension_count: 0,
            }
        );
        let blocks = block.display_id_data_blocks().unwrap();
        assert_eq!(blocks.len(), 1);
        assert_eq!(
            blocks[0].view().unwrap(),
            DisplayIdDataBlockView::DetailedTiming {
                timings: vec![DisplayIdDetailedTiming {
                    pixel_clock_khz: 60_000,
                    h_active: 1920,
                    h_blank: 280,
                    h_sync_offset: 88,
                    h_sync_width: 44,
                    v_active: 1080,
                    v_blank: 45,
                    v_sync_offset: 5,
                    v_sync_width: 6,
                    h_sync_positive: true,
                    v_sync_positive: true,
                    aspect_ratio: DisplayIdAspectRatio::OneToOne,
                    interlaced: false,
                    stereo_3d: DisplayIdStereo3d::Mono,
                    preferred: true,
                    ycbcr420: false,
                }]
            }
        );
    }

    #[test]
    fn reads_displayid_parameters_and_preserves_unknown_blocks() {
        let mut block = EdidBlock::new_default();
        block.raw[0] = 0x70;
        block.raw[1] = 1;
        block.raw[2] = 3 + 29 + 3 + 2;
        block.raw[3] = 3;
        block.raw[5..8].copy_from_slice(&[0x21, 2, 29]);
        block.raw[8..10].copy_from_slice(&600u16.to_le_bytes());
        block.raw[10..12].copy_from_slice(&340u16.to_le_bytes());
        block.raw[12..14].copy_from_slice(&1920u16.to_le_bytes());
        block.raw[14..16].copy_from_slice(&1080u16.to_le_bytes());
        block.raw[16] = 0x80;
        block.raw[17..29].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
        block.raw[29..31].copy_from_slice(&1000u16.to_le_bytes());
        block.raw[31..33].copy_from_slice(&800u16.to_le_bytes());
        block.raw[33..35].copy_from_slice(&2u16.to_le_bytes());
        block.raw[35] = 0x15;
        block.raw[36] = 0x20;
        block.raw[37..40].copy_from_slice(&[0x55, 7, 2]);
        block.raw[40..42].copy_from_slice(&[0xAA, 0xBB]);
        block.raw[42] = block.raw[1..42]
            .iter()
            .fold(0u8, |sum, &byte| sum.wrapping_sub(byte));
        block.update_checksum();

        assert_eq!(
            block.display_id_data_blocks().unwrap()[0].view().unwrap(),
            DisplayIdDataBlockView::DisplayParameters {
                parameters: DisplayIdDisplayParameters {
                    horizontal_image_size_mm: 600,
                    vertical_image_size_mm: 340,
                    horizontal_pixel_count: 1920,
                    vertical_pixel_count: 1080,
                    features: 0x80,
                    primary_color_1: [1, 2, 3],
                    primary_color_2: [4, 5, 6],
                    primary_color_3: [7, 8, 9],
                    white_point: [10, 11, 12],
                    max_luminance_full: 1000,
                    max_luminance_10_percent: 800,
                    min_luminance: 2,
                    color_depth_and_technology: 0x15,
                    gamma_eotf: 0x20,
                    raw: block.raw[8..37].to_vec(),
                }
            }
        );
        assert_eq!(
            block.display_id_data_blocks().unwrap()[1].view().unwrap(),
            DisplayIdDataBlockView::Unknown {
                tag: 0x55,
                payload: vec![0xAA, 0xBB],
            }
        );
    }

    #[test]
    fn decodes_displayid_type_one_timing_clock_units() {
        let block = super::DisplayIdDataBlock {
            tag: 0x03,
            revision: 1,
            payload: vec![0; 20],
        };
        assert_eq!(
            block.view().unwrap(),
            DisplayIdDataBlockView::DetailedTiming {
                timings: vec![DisplayIdDetailedTiming {
                    pixel_clock_khz: 10,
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
                }]
            }
        );
    }

    #[test]
    fn type_1_7_timing_preserves_byte3_field_semantics() {
        // Tag 0x22, revision 1: byte 3 bit 7 means "preferred".
        // byte3 = 0xB6 = aspect 6 (64:27) | interlaced (0x10) | 3D stereo (0x20) | preferred (0x80).
        let block = DisplayIdDataBlock {
            tag: 0x22,
            revision: 1,
            payload: {
                let mut p = vec![0u8; 20];
                p[3] = 0xB6;
                p
            },
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::DetailedTiming { timings } = &view else {
            panic!("expected detailed timing view");
        };
        assert_eq!(timings.len(), 1);
        assert_eq!(
            timings[0].aspect_ratio,
            DisplayIdAspectRatio::SixtyFourToTwentySeven
        );
        assert!(timings[0].interlaced);
        assert_eq!(timings[0].stereo_3d, DisplayIdStereo3d::Stereo3d);
        assert!(timings[0].preferred);
        assert!(!timings[0].ycbcr420);

        // Re-encoding a revision<2 block reproduces byte 3 exactly.
        let encoded = view.to_data_block_with_tag(0x22).unwrap();
        assert_eq!(encoded.payload[3], 0xB6);

        // Same payload in a revision>=2 block: bit 7 means YCbCr 4:2:0, not preferred.
        let block_r2 = DisplayIdDataBlock {
            tag: 0x22,
            revision: 2,
            payload: {
                let mut p = vec![0u8; 20];
                p[3] = 0xB6;
                p
            },
        };
        let view_r2 = block_r2.view().unwrap();
        let DisplayIdDataBlockView::DetailedTiming { timings } = &view_r2 else {
            panic!("expected detailed timing view");
        };
        assert!(!timings[0].preferred);
        assert!(timings[0].ycbcr420);
        let encoded_r2 = view_r2.to_data_block_with_tag(0x22).unwrap();
        assert_eq!(encoded_r2.payload[3], 0xB6);
    }

    #[test]
    fn type_1_7_timing_preserves_reserved_aspect_and_stereo_values() {
        // Reserved aspect (0xA = 10) and reserved stereo (0x3) round-trip verbatim.
        let block = DisplayIdDataBlock {
            tag: 0x03,
            revision: 0,
            payload: {
                let mut p = vec![0u8; 20];
                // aspect=0xA, stereo=0x3 (bit 6:5 => 0x60)
                p[3] = 0x60 | 0x0A;
                p
            },
        };
        let view = block.view().unwrap();
        let DisplayIdDataBlockView::DetailedTiming { timings } = &view else {
            panic!("expected detailed timing view");
        };
        assert_eq!(timings[0].aspect_ratio, DisplayIdAspectRatio::Reserved(10));
        assert_eq!(timings[0].stereo_3d, DisplayIdStereo3d::Reserved);
        let encoded = view.to_data_block_with_tag(0x03).unwrap();
        assert_eq!(encoded.payload[3], 0x6A);
    }

    #[test]
    fn decodes_displayid_v1_display_parameters_tag() {
        // Real Apple 5K panel payload from DisplayID 1.3 tag 0x01 (12 bytes).
        let block = super::DisplayIdDataBlock {
            tag: 0x01,
            revision: 0,
            payload: vec![
                0x40, 0x17, 0x14, 0x0D, 0x00, 0x14, 0x40, 0x0B, 0x10, 0x78, 0x4E, 0xBB,
            ],
        };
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
        assert_eq!(parameters.native_bpc(), 12);
        assert_eq!(parameters.overall_bpc(), 12);
        let gamma = parameters.gamma_value().unwrap();
        assert!((gamma - 2.2).abs() < 1e-6, "gamma = {gamma}");
        let aspect = parameters.aspect_ratio_value();
        assert!((aspect - 1.78).abs() < 1e-6, "aspect = {aspect}");
        assert_eq!(view.to_data_block().unwrap(), block);
        assert_eq!(view.to_data_block_with_tag(0x01).unwrap(), block);

        // Editing fields rewrites the 12-byte payload.
        let mut edited = parameters.clone();
        edited.vertical_pixel_count = 2160;
        edited.gamma = 0xFF;
        edited.dynamic_bpc = 0x99;
        let encoded = DisplayIdDataBlockView::DisplayParameters1x { parameters: edited }
            .to_data_block()
            .unwrap();
        assert_eq!(encoded.tag, 0x01);
        assert_eq!(encoded.revision, 0);
        assert_eq!(
            encoded.payload,
            vec![
                0x40, 0x17, 0x14, 0x0D, 0x00, 0x14, 0x70, 0x08, 0x10, 0xFF, 0x4E, 0x99,
            ]
        );
        let DisplayIdDataBlockView::DisplayParameters1x {
            parameters: decoded,
        } = encoded.view().unwrap()
        else {
            panic!("expected DisplayParameters1x view");
        };
        assert_eq!(decoded.vertical_pixel_count, 2160);
        assert_eq!(decoded.gamma_value(), None);
        assert_eq!(decoded.native_bpc(), 10);
        assert_eq!(decoded.overall_bpc(), 10);

        // 1.x parameters require exactly 12 bytes; the 29-byte layout is 2.0 tag 0x21.
        for length in [11, 13, 29] {
            assert!(matches!(
                super::DisplayIdDataBlock {
                    tag: 0x01,
                    revision: 0,
                    payload: vec![0; length],
                }
                .view(),
                Err(ExtensionError::InvalidDisplayIdDataBlockLength {
                    tag: 0x01,
                    length: actual,
                    minimum: 12,
                    multiple: 0,
                }) if actual == length
            ));
        }
        assert!(matches!(
            super::DisplayIdDataBlock {
                tag: 0x21,
                revision: 0,
                payload: vec![0; 29],
            }
            .view()
            .unwrap(),
            DisplayIdDataBlockView::DisplayParameters { .. }
        ));
    }

    #[test]
    fn rejects_incomplete_displayid_data_block_header() {
        let mut block = EdidBlock::new_default();
        block.raw[0] = 0x70;
        block.raw[1] = 0x20;
        block.raw[2] = 1;
        block.raw[5] = 0x55;
        block.raw[6] = block.raw[1..6]
            .iter()
            .fold(0u8, |sum, &byte| sum.wrapping_sub(byte));
        block.update_checksum();
        assert!(matches!(
            block.display_id_data_blocks(),
            Err(ExtensionError::TruncatedDisplayIdDataBlockHeader {
                offset: 5,
                available: 1
            })
        ));
    }

    #[test]
    fn rejects_invalid_displayid_lengths_and_checksum() {
        let mut block = EdidBlock::new_default();
        block.raw[0] = 0x70;
        block.raw[1] = 0x20;
        block.raw[2] = 4;
        block.raw[5..8].copy_from_slice(&[0x22, 1, 20]);
        block.raw[8] = 0xAA;
        block.raw[9] = block.raw[1..9]
            .iter()
            .fold(0u8, |sum, &byte| sum.wrapping_sub(byte));
        block.update_checksum();
        assert!(matches!(
            block.display_id_data_blocks(),
            Err(ExtensionError::TruncatedDisplayIdDataBlock {
                offset: 5,
                tag: 0x22,
                length: 20,
                available: 1
            })
        ));

        block.raw[2] = 0;
        block.raw[5] = 1;
        block.update_checksum();
        assert!(matches!(
            block.display_id_header(),
            Err(ExtensionError::InvalidDisplayIdChecksum { .. })
        ));
    }

    #[test]
    fn cta_vendor_specific_data_blocks_decode_correctly() {
        use super::CtaVendorSpecificBlock;

        // HDMI 1.4b VSDB
        let hdmi14b_payload = vec![0x03, 0x0C, 0x00, 0x10, 0x00, 0x38, 0x3C, 0x20];
        let block = CtaDataBlock {
            tag: 3,
            payload: hdmi14b_payload.clone(),
        };
        match block.view().unwrap() {
            CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::Hdmi14b {
                physical_address,
                max_tmds_clock_mhz,
                deep_color_flags,
                feature_flags,
                raw,
            }) => {
                assert_eq!(physical_address, [0x10, 0x00]);
                assert_eq!(max_tmds_clock_mhz, Some(300)); // 0x3C * 5 = 60 * 5 = 300
                assert_eq!(deep_color_flags, 0x38);
                assert_eq!(feature_flags, 0x20);
                assert_eq!(raw, hdmi14b_payload);
            }
            other => panic!("expected Hdmi14b, got {other:?}"),
        }

        // HDMI Forum VSDB
        let hf_payload = vec![0xD8, 0x5D, 0xC4, 0x01, 0x78, 0xDC, 0x00, 0x01];
        let block = CtaDataBlock {
            tag: 3,
            payload: hf_payload.clone(),
        };
        match block.view().unwrap() {
            CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::HdmiForum {
                version,
                max_tmds_character_rate_mhz,
                scdc_flags,
                deep_color_420_flags,
                raw,
                ..
            }) => {
                assert_eq!(version, 1);
                assert_eq!(max_tmds_character_rate_mhz, Some(600)); // 0x78 * 5 = 120 * 5 = 600
                assert_eq!(scdc_flags, 0xDC);
                assert_eq!(deep_color_420_flags, 0x00);
                assert_eq!(raw, hf_payload);
            }
            other => panic!("expected HdmiForum, got {other:?}"),
        }

        // Other VSDB (e.g. unknown vendor OUI [0xAA, 0xBB, 0xCC])
        let unknown_payload = vec![0xAA, 0xBB, 0xCC, 0x11, 0x22, 0x33];
        let block = CtaDataBlock {
            tag: 3,
            payload: unknown_payload.clone(),
        };
        match block.view().unwrap() {
            CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::Other { oui, payload }) => {
                assert_eq!(oui, [0xAA, 0xBB, 0xCC]);
                assert_eq!(payload, vec![0x11, 0x22, 0x33]);
            }
            other => panic!("expected Other, got {other:?}"),
        }

        // Truncated VSDB (< 3 bytes)
        let truncated = CtaDataBlock {
            tag: 3,
            payload: vec![0x03, 0x0C],
        };
        assert!(matches!(
            truncated.view(),
            Err(ExtensionError::TruncatedVendorSpecificDataBlock { length: 2 })
        ));
    }

    #[test]
    fn cta_vendor_specific_video_blocks_decode_dolby_vision_versions() {
        fn dolby(block: &CtaDataBlock) -> CtaDolbyVisionVsvdb {
            let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
                CtaVendorSpecificVideoBlock::DolbyVision(vision),
            )) = block.view().unwrap()
            else {
                panic!("expected DolbyVision VSVDB");
            };
            vision
        }

        // Version 0 payload from Vizio VIZ1018 (linuxhw corpus).
        let v0_payload = vec![
            0x01, 0x46, 0xD0, 0x00, 0x00, 0x5C, 0xAA, 0x4F, 0x5D, 0x44, 0xA2, 0xC1, 0x26, 0x0D,
            0x14, 0x50, 0x54, 0x64, 0x09, 0xBA, 0x28, 0x00, 0x00, 0x00, 0x00,
        ];
        let v0_block = CtaDataBlock {
            tag: 7,
            payload: v0_payload.clone(),
        };
        let CtaDolbyVisionVsvdb::V0(v0) = dolby(&v0_block) else {
            panic!("expected version 0");
        };
        assert!(!v0.supports_yuv422_12bit);
        assert!(!v0.supports_2160p60);
        assert!(!v0.supports_global_dimming);
        assert_eq!(v0.red, CtaDolbyVisionChromaticity { x: 2725, y: 1276 });
        assert_eq!(v0.green, CtaDolbyVisionChromaticity { x: 1093, y: 2605 });
        assert_eq!(v0.blue, CtaDolbyVisionChromaticity { x: 620, y: 209 });
        assert_eq!(v0.white, CtaDolbyVisionChromaticity { x: 1281, y: 1348 });
        assert_eq!(v0.target_min_pq, 150);
        assert_eq!(v0.target_max_pq, 2980);
        assert_eq!((v0.dm_version_major, v0.dm_version_minor), (2, 8));
        assert_eq!(v0.raw, v0_payload);
        assert_eq!(v0_block.view().unwrap().to_data_block().unwrap(), v0_block);

        let mut edited_v0 = v0.clone();
        edited_v0.supports_global_dimming = true;
        edited_v0.target_min_pq = 100;
        edited_v0.red = CtaDolbyVisionChromaticity { x: 0xABC, y: 0xDEF };
        let encoded = CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
            CtaVendorSpecificVideoBlock::DolbyVision(CtaDolbyVisionVsvdb::V0(edited_v0.clone())),
        ))
        .to_data_block()
        .unwrap();
        assert_eq!(&encoded.payload[21..], &[0, 0, 0, 0]);
        let CtaDolbyVisionVsvdb::V0(decoded) = dolby(&encoded) else {
            panic!("expected version 0");
        };
        edited_v0.raw = encoded.payload.clone();
        assert_eq!(decoded, edited_v0);

        // Version 1 packed unique primaries from Goldstar 549A07EB853A.
        let v1_packed = CtaDataBlock {
            tag: 7,
            payload: vec![
                0x01, 0x46, 0xD0, 0x00, 0x2A, 0x1D, 0x09, 0x01, 0x8A, 0x5C, 0xA3,
            ],
        };
        let CtaDolbyVisionVsvdb::V1(v1) = dolby(&v1_packed) else {
            panic!("expected version 1");
        };
        assert!(!v1.supports_yuv422_12bit);
        assert!(v1.supports_2160p60);
        assert!(v1.supports_global_dimming);
        assert_eq!(v1.dm_version, 4);
        assert!(v1.p3d65_colorimetry);
        assert!(v1.supports_low_latency);
        assert_eq!(v1.target_min_luminance_code, 4);
        assert_eq!(v1.target_max_luminance_code, 14);
        assert_eq!(v1.red, CtaDolbyVisionChromaticity { x: 2880, y: 1216 });
        assert_eq!(v1.green, CtaDolbyVisionChromaticity { x: 1104, y: 2784 });
        assert_eq!(v1.blue, CtaDolbyVisionChromaticity { x: 512, y: 128 });
        assert_eq!(
            v1_packed.view().unwrap().to_data_block().unwrap(),
            v1_packed
        );

        // Version 1 direct 8-bit primaries (10-byte vendor payload) from
        // Goldstar 6C555984DE5C.
        let v1_direct = CtaDataBlock {
            tag: 7,
            payload: vec![
                0x01, 0x46, 0xD0, 0x00, 0x24, 0x18, 0x09, 0x00, 0xAD, 0x52, 0x44, 0xA9, 0x23, 0x0C,
            ],
        };
        let CtaDolbyVisionVsvdb::V1(v1d) = dolby(&v1_direct) else {
            panic!("expected version 1");
        };
        assert_eq!(v1d.dm_version, 3);
        assert!(!v1d.supports_2160p60);
        assert!(v1d.p3d65_colorimetry);
        assert_eq!(v1d.target_max_luminance_code, 12);
        assert_eq!(v1d.red, CtaDolbyVisionChromaticity { x: 2768, y: 1312 });
        assert_eq!(v1d.green, CtaDolbyVisionChromaticity { x: 1088, y: 2704 });
        assert_eq!(v1d.blue, CtaDolbyVisionChromaticity { x: 560, y: 192 });
        assert_eq!(
            v1_direct.view().unwrap().to_data_block().unwrap(),
            v1_direct
        );

        // Version 2 from Dell DELA246.
        let v2_block = CtaDataBlock {
            tag: 7,
            payload: vec![
                0x01, 0x46, 0xD0, 0x00, 0x4C, 0x02, 0x5D, 0x7B, 0x6E, 0x85, 0x76,
            ],
        };
        let CtaDolbyVisionVsvdb::V2(v2) = dolby(&v2_block) else {
            panic!("expected version 2");
        };
        assert!(!v2.supports_yuv422_12bit);
        assert!(!v2.supports_backlight_control);
        assert!(!v2.supports_global_dimming);
        assert_eq!(v2.dm_version, 5);
        assert_eq!(v2.backlight_min_luminance_nits, 75);
        assert_eq!(v2.interface, CtaDolbyVisionInterface::LowLatencyHdmi);
        assert_eq!(v2.deep_color_444, CtaDolbyVisionDeepColor::Bit12);
        assert_eq!(v2.target_min_pq, 0);
        assert_eq!(v2.target_max_pq, 2770);
        assert_eq!(v2.red, CtaDolbyVisionChromaticity { x: 2816, y: 1248 });
        assert_eq!(v2.green, CtaDolbyVisionChromaticity { x: 976, y: 2928 });
        assert_eq!(v2.blue, CtaDolbyVisionChromaticity { x: 592, y: 224 });
        assert_eq!(v2_block.view().unwrap().to_data_block().unwrap(), v2_block);

        let mut edited_v2 = v2.clone();
        edited_v2.supports_backlight_control = true;
        edited_v2.supports_global_dimming = true;
        edited_v2.backlight_min_luminance_nits = 50;
        edited_v2.interface = CtaDolbyVisionInterface::StandardLowLatencyHdmi;
        edited_v2.deep_color_444 = CtaDolbyVisionDeepColor::Bit10;
        edited_v2.target_min_pq = 620;
        edited_v2.target_max_pq = 4070;
        edited_v2.blue = CtaDolbyVisionChromaticity { x: 624, y: 240 };
        let encoded = CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
            CtaVendorSpecificVideoBlock::DolbyVision(CtaDolbyVisionVsvdb::V2(edited_v2.clone())),
        ))
        .to_data_block()
        .unwrap();
        let CtaDolbyVisionVsvdb::V2(decoded) = dolby(&encoded) else {
            panic!("expected version 2");
        };
        edited_v2.raw = encoded.payload.clone();
        assert_eq!(decoded, edited_v2);
    }

    #[test]
    fn cta_vendor_specific_video_blocks_hdr10plus_other_and_errors() {
        // HDR10+ payload from Samsung SAME035 (byte 0x39).
        let hdr_payload = vec![0x01, 0x8B, 0x84, 0x90, 0x39];
        let hdr_block = CtaDataBlock {
            tag: 7,
            payload: hdr_payload.clone(),
        };
        let view = hdr_block.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
            CtaVendorSpecificVideoBlock::Hdr10Plus(hdr),
        )) = &view
        else {
            panic!("expected HDR10+ VSVDB");
        };
        assert_eq!(hdr.application_version, 1);
        assert_eq!(hdr.full_frame_peak_luminance_index, 2);
        assert_eq!(hdr.peak_luminance_index, 3);
        assert_eq!(hdr.raw, hdr_payload);
        assert_eq!(view.to_data_block().unwrap(), hdr_block);

        // Trailing vendor bytes are preserved when editing typed fields.
        let mut with_tail = hdr.clone();
        with_tail.raw.push(0xAA);
        with_tail.application_version = 2;
        with_tail.full_frame_peak_luminance_index = 1;
        with_tail.peak_luminance_index = 15;
        let encoded = CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
            CtaVendorSpecificVideoBlock::Hdr10Plus(with_tail.clone()),
        ))
        .to_data_block()
        .unwrap();
        assert_eq!(encoded.payload, vec![0x01, 0x8B, 0x84, 0x90, 0xF6, 0xAA]);
        let mut expected = with_tail;
        expected.raw = encoded.payload.clone();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
            CtaVendorSpecificVideoBlock::Hdr10Plus(decoded),
        )) = encoded.view().unwrap()
        else {
            panic!("expected HDR10+ VSVDB");
        };
        assert_eq!(decoded, expected);

        // Unknown OUI and unsupported Dolby Vision version stay verbatim.
        let other = CtaDataBlock {
            tag: 7,
            payload: vec![0x01, 0xAA, 0xBB, 0xCC, 0x11, 0x22],
        };
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
            CtaVendorSpecificVideoBlock::Other { oui, payload },
        )) = other.view().unwrap()
        else {
            panic!("expected Other VSVDB");
        };
        assert_eq!(oui, [0xAA, 0xBB, 0xCC]);
        assert_eq!(payload, vec![0x11, 0x22]);
        assert_eq!(other.view().unwrap().to_data_block().unwrap(), other);

        let unsupported_dolby = CtaDataBlock {
            tag: 7,
            payload: vec![0x01, 0x46, 0xD0, 0x00, 0x60, 0xAA],
        };
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
            CtaVendorSpecificVideoBlock::Other { oui, payload },
        )) = unsupported_dolby.view().unwrap()
        else {
            panic!("expected Other VSVDB");
        };
        assert_eq!(oui, [0x46, 0xD0, 0x00]);
        assert_eq!(payload, vec![0x60, 0xAA]);
        assert_eq!(
            unsupported_dolby.view().unwrap().to_data_block().unwrap(),
            unsupported_dolby
        );

        // Truncated VSVDB shapes.
        let cases = [
            (vec![0x01, 0x46, 0xD0], 3usize, 4usize),
            (vec![0x01, 0x46, 0xD0, 0x00], 4, 5),
            (vec![0x01, 0x46, 0xD0, 0x00, 0x00], 5, 21),
            (vec![0x01, 0x46, 0xD0, 0x00, 0x20], 5, 11),
            (vec![0x01, 0x46, 0xD0, 0x00, 0x40], 5, 11),
            (vec![0x01, 0x8B, 0x84, 0x90], 4, 5),
        ];
        for (payload, length, minimum) in cases {
            let block = CtaDataBlock { tag: 7, payload };
            assert!(
                matches!(
                    block.view(),
                    Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag: 0x01,
                        length: actual_length,
                        minimum: actual_minimum,
                    }) if actual_length == length && actual_minimum == minimum
                ),
                "unexpected result for length {length} minimum {minimum}"
            );
        }

        // Encoder validation.
        let wrong_tag = CtaHdr10PlusVsvdb {
            application_version: 0,
            full_frame_peak_luminance_index: 0,
            peak_luminance_index: 0,
            raw: vec![0x02, 0x8B, 0x84, 0x90, 0x00],
        };
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
                CtaVendorSpecificVideoBlock::Hdr10Plus(wrong_tag)
            ))
            .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                expected_tag: 0x01,
                actual_tag: Some(0x02),
                length: 5,
            })
        ));
        let wrong_oui = CtaHdr10PlusVsvdb {
            application_version: 0,
            full_frame_peak_luminance_index: 0,
            peak_luminance_index: 0,
            raw: vec![0x01, 0x00, 0x00, 0x00, 0x00],
        };
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
                CtaVendorSpecificVideoBlock::Hdr10Plus(wrong_oui)
            ))
            .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaVendorOui {
                expected: [0x8B, 0x84, 0x90],
                actual: [0x00, 0x00, 0x00],
            })
        ));
        let short_raw = CtaHdr10PlusVsvdb {
            application_version: 0,
            full_frame_peak_luminance_index: 0,
            peak_luminance_index: 0,
            raw: vec![0x01, 0x8B, 0x84, 0x90],
        };
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
                CtaVendorSpecificVideoBlock::Hdr10Plus(short_raw)
            ))
            .to_data_block(),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: 4,
                minimum: 5,
            })
        ));
        let bad_hdr_value = CtaHdr10PlusVsvdb {
            application_version: 4,
            full_frame_peak_luminance_index: 0,
            peak_luminance_index: 0,
            raw: vec![0x01, 0x8B, 0x84, 0x90, 0x00],
        };
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
                CtaVendorSpecificVideoBlock::Hdr10Plus(bad_hdr_value)
            ))
            .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "application_version",
                value: 4,
                maximum: 3,
            })
        ));
        let bad_dolby_value = CtaDolbyVisionV0 {
            supports_yuv422_12bit: false,
            supports_2160p60: false,
            supports_global_dimming: false,
            red: CtaDolbyVisionChromaticity { x: 0x1000, y: 0 },
            green: CtaDolbyVisionChromaticity { x: 0, y: 0 },
            blue: CtaDolbyVisionChromaticity { x: 0, y: 0 },
            white: CtaDolbyVisionChromaticity { x: 0, y: 0 },
            target_min_pq: 0,
            target_max_pq: 0,
            dm_version_major: 0,
            dm_version_minor: 0,
            raw: vec![
                0x01, 0x46, 0xD0, 0x00, 0x00, 0x5C, 0xAA, 0x4F, 0x5D, 0x44, 0xA2, 0xC1, 0x26, 0x0D,
                0x14, 0x50, 0x54, 0x64, 0x09, 0xBA, 0x28, 0x00, 0x00, 0x00, 0x00,
            ],
        };
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
                CtaVendorSpecificVideoBlock::DolbyVision(CtaDolbyVisionVsvdb::V0(bad_dolby_value))
            ))
            .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaVendorField { field: "red.x" })
        ));
        let too_long = CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(
            CtaVendorSpecificVideoBlock::Other {
                oui: [0xAA, 0xBB, 0xCC],
                payload: vec![0; 28],
            },
        ))
        .to_data_block();
        assert!(matches!(
            too_long,
            Err(ExtensionWriteError::CtaPayloadTooLong {
                length: 32,
                maximum: 31,
            })
        ));
    }

    #[test]
    fn cta_vendor_specific_video_blocks_accessor_collects_blocks() {
        let blocks = vec![
            CtaDataBlock {
                tag: 7,
                payload: vec![0x01, 0x8B, 0x84, 0x90, 0x39],
            },
            CtaDataBlock {
                tag: 7,
                payload: vec![0x0E, 0x10],
            },
            CtaDataBlock {
                tag: 7,
                payload: vec![
                    0x01, 0x46, 0xD0, 0x00, 0x4C, 0x02, 0x5D, 0x7B, 0x6E, 0x85, 0x76,
                ],
            },
        ];
        let block = EdidBlock::from_cta_data_blocks_and_timings(3, &blocks, &[]).unwrap();
        let vendors = block.cta_vendor_specific_video_blocks().unwrap();
        assert_eq!(vendors.len(), 2);
        assert!(matches!(
            vendors[0],
            CtaVendorSpecificVideoBlock::Hdr10Plus(_)
        ));
        assert!(matches!(
            vendors[1],
            CtaVendorSpecificVideoBlock::DolbyVision(CtaDolbyVisionVsvdb::V2(_))
        ));
    }

    #[test]
    fn cta_vendor_specific_audio_blocks_decode_dolby_other_and_errors() {
        // Real Denon block: version 1, all zone flags and MAT PCM set.
        let block = CtaDataBlock {
            tag: 7,
            payload: vec![0x11, 0x46, 0xD0, 0x00, 0xF0, 0x01],
        };
        let view = block.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificAudio(
            CtaVendorSpecificAudioBlock::Dolby(dolby),
        )) = &view
        else {
            panic!("expected Dolby VSADB view");
        };
        assert_eq!(dolby.version, 1);
        assert!(dolby.headphone_playback_only);
        assert!(dolby.height_speaker_zone_present);
        assert!(dolby.surround_speaker_zone_present);
        assert!(dolby.center_speaker_zone_present);
        assert!(dolby.mat_pcm_48khz_only);
        assert_eq!(dolby.raw, block.payload);
        assert_eq!(view.to_data_block().unwrap(), block);

        // Editing preserves the reserved flag bit and trailing bytes.
        let raw_block = CtaDataBlock {
            tag: 7,
            payload: vec![0x11, 0x46, 0xD0, 0x00, 0x08, 0xA0, 0x55],
        };
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificAudio(
            CtaVendorSpecificAudioBlock::Dolby(mut edited),
        )) = raw_block.view().unwrap()
        else {
            panic!("expected Dolby VSADB view");
        };
        assert_eq!(edited.version, 1);
        assert!(!edited.headphone_playback_only);
        assert!(!edited.mat_pcm_48khz_only);
        edited.version = 8;
        edited.headphone_playback_only = true;
        edited.surround_speaker_zone_present = true;
        edited.mat_pcm_48khz_only = true;
        let encoded = CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificAudio(
            CtaVendorSpecificAudioBlock::Dolby(edited.clone()),
        ))
        .to_data_block()
        .unwrap();
        assert_eq!(
            encoded.payload,
            vec![0x11, 0x46, 0xD0, 0x00, 0xAF, 0xA1, 0x55]
        );

        // Unrepresentable versions and malformed raw templates are rejected.
        for version in [0, 9] {
            let bad = CtaDolbyAudio {
                version,
                ..edited.clone()
            };
            assert!(matches!(
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificAudio(
                    CtaVendorSpecificAudioBlock::Dolby(bad)
                ))
                .to_data_block(),
                Err(ExtensionWriteError::InvalidCtaVendorField { field: "version" })
            ));
        }
        let wrong_tag = CtaDolbyAudio {
            raw: vec![0x01, 0x46, 0xD0, 0x00, 0x00, 0x00],
            ..edited.clone()
        };
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificAudio(
                CtaVendorSpecificAudioBlock::Dolby(wrong_tag)
            ))
            .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                expected_tag: 0x11,
                actual_tag: Some(0x01),
                length: 6,
            })
        ));
        let wrong_oui = CtaDolbyAudio {
            raw: vec![0x11, 0x00, 0x00, 0x00, 0x00, 0x00],
            ..edited.clone()
        };
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificAudio(
                CtaVendorSpecificAudioBlock::Dolby(wrong_oui)
            ))
            .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaVendorOui {
                expected: [0x46, 0xD0, 0x00],
                actual: [0x00, 0x00, 0x00],
            })
        ));
        let short_raw = CtaDolbyAudio {
            raw: vec![0x11, 0x46, 0xD0, 0x00, 0x00],
            ..edited.clone()
        };
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificAudio(
                CtaVendorSpecificAudioBlock::Dolby(short_raw)
            ))
            .to_data_block(),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: 5,
                minimum: 6,
            })
        ));

        // Unknown vendor OUIs keep their OUI and payload verbatim.
        let other = CtaDataBlock {
            tag: 7,
            payload: vec![0x11, 0x04, 0x03, 0x02, 0x10, 0x11],
        };
        let other_view = other.view().unwrap();
        assert!(matches!(
            &other_view,
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VendorSpecificAudio(
                CtaVendorSpecificAudioBlock::Other { oui, payload }
            )) if *oui == [0x04, 0x03, 0x02] && *payload == vec![0x10, 0x11]
        ));
        assert_eq!(other_view.to_data_block().unwrap(), other);

        // Truncated views report the extended tag and minimum size.
        for (payload, length, minimum) in [
            (vec![0x11, 0x46, 0xD0], 3, 4),
            (vec![0x11, 0x46, 0xD0, 0x00, 0x70], 5, 6),
        ] {
            assert!(matches!(
                CtaDataBlock { tag: 7, payload }.view(),
                Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag: 0x11,
                    length: actual,
                    minimum: actual_min,
                }) if actual == length && actual_min == minimum
            ));
        }

        // Accessor collects both Dolby and other-vendor blocks.
        let blocks = vec![
            block,
            CtaDataBlock {
                tag: 7,
                payload: vec![0x0E, 0x10],
            },
            other,
        ];
        let edid_block = EdidBlock::from_cta_data_blocks_and_timings(3, &blocks, &[]).unwrap();
        let vendors = edid_block.cta_vendor_specific_audio_blocks().unwrap();
        assert_eq!(vendors.len(), 2);
        assert!(matches!(
            &vendors[0],
            CtaVendorSpecificAudioBlock::Dolby(audio) if audio.version == 1
        ));
        assert!(matches!(
            vendors[1],
            CtaVendorSpecificAudioBlock::Other {
                oui: [0x04, 0x03, 0x02],
                ..
            }
        ));
    }

    #[test]
    fn cta_hdmi_forum_eeodb_view_and_roundtrip() {
        let block = CtaDataBlock {
            tag: 7,
            payload: vec![0x78, 0x02],
        };
        let view = block.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumEeodb(eeodb)) = &view
        else {
            panic!("expected HdmiForumEeodb view");
        };
        assert_eq!(eeodb.extension_count, 2);
        assert_eq!(eeodb.raw, vec![0x78, 0x02]);
        assert_eq!(view.to_data_block().unwrap(), block);

        // Editing the count preserves trailing bytes.
        let with_tail = CtaDataBlock {
            tag: 7,
            payload: vec![0x78, 0x02, 0xAA, 0xBB],
        };
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumEeodb(mut eeodb)) =
            with_tail.view().unwrap()
        else {
            panic!("expected HdmiForumEeodb view");
        };
        eeodb.extension_count = 5;
        let encoded = CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumEeodb(eeodb))
            .to_data_block()
            .unwrap();
        assert_eq!(encoded.payload, vec![0x78, 0x05, 0xAA, 0xBB]);

        // Truncated views and malformed raw templates are rejected.
        assert!(matches!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x78],
            }
            .view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x78,
                length: 1,
                minimum: 2,
            })
        ));
        let wrong_tag = CtaHdmiForumEeodb {
            extension_count: 2,
            raw: vec![0x22, 0x02],
        };
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumEeodb(wrong_tag))
                .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                expected_tag: 0x78,
                actual_tag: Some(0x22),
                length: 2,
            })
        ));
        let short_raw = CtaHdmiForumEeodb {
            extension_count: 2,
            raw: vec![0x78],
        };
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumEeodb(short_raw))
                .to_data_block(),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: 1,
                minimum: 2,
            })
        ));
    }

    #[test]
    fn cta_info_frame_data_block_roundtrip_and_errors() {
        // Real Hitachi block: no header, no VSIFs, one SPD InfoFrame entry.
        let block = CtaDataBlock {
            tag: 7,
            payload: vec![0x20, 0x00, 0x00, 0x03],
        };
        let view = block.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::InfoFrameDataBlock(info)) = &view
        else {
            panic!("expected InfoFrameDataBlock view");
        };
        assert_eq!(info.header_length(), 0);
        assert_eq!(info.header, Vec::<u8>::new());
        assert_eq!(info.vsif_count, 0);
        assert_eq!(
            info.entries,
            vec![CtaInfoFrameEntry {
                info_frame_type: 3,
                oui: None,
                raw: vec![0x03],
            }]
        );
        assert_eq!(info.raw, block.payload);
        assert_eq!(view.to_data_block().unwrap(), block);

        // Real Insignia block: three VSIFs declared, no entry bytes present.
        let no_entries = CtaDataBlock {
            tag: 7,
            payload: vec![0x20, 0x00, 0x03],
        };
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::InfoFrameDataBlock(info)) =
            no_entries.view().unwrap()
        else {
            panic!("expected InfoFrameDataBlock view");
        };
        assert_eq!(info.vsif_count, 3);
        assert!(info.entries.is_empty());
        let encoded =
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::InfoFrameDataBlock(info))
                .to_data_block()
                .unwrap();
        assert_eq!(encoded, no_entries);

        // Synthetic block with header bytes, VSIF OUIs, and ordinary entries.
        let raw_block = CtaDataBlock {
            tag: 7,
            payload: vec![
                0x20, 0x45, 0x02, 0xAA, 0xBB, 0x01, 0x46, 0xD0, 0x00, 0x02, 0x01, 0x11, 0x22, 0x33,
            ],
        };
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::InfoFrameDataBlock(mut edited)) =
            raw_block.view().unwrap()
        else {
            panic!("expected InfoFrameDataBlock view");
        };
        assert_eq!(edited.header_length(), 2);
        assert_eq!(edited.header, vec![0xAA, 0xBB]);
        assert_eq!(edited.vsif_count, 2);
        assert_eq!(edited.entries.len(), 3);
        assert_eq!(
            edited.entries[0],
            CtaInfoFrameEntry {
                info_frame_type: 1,
                oui: Some([0x46, 0xD0, 0x00]),
                raw: vec![0x01, 0x46, 0xD0, 0x00],
            }
        );
        assert_eq!(
            edited.entries[1],
            CtaInfoFrameEntry {
                info_frame_type: 2,
                oui: None,
                raw: vec![0x02],
            }
        );
        assert_eq!(
            edited.entries[2],
            CtaInfoFrameEntry {
                info_frame_type: 1,
                oui: Some([0x11, 0x22, 0x33]),
                raw: vec![0x01, 0x11, 0x22, 0x33],
            }
        );
        edited.header.push(0xCC);
        edited.vsif_count = 7;
        edited.entries[1].info_frame_type = 4;
        let encoded =
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::InfoFrameDataBlock(edited))
                .to_data_block()
                .unwrap();
        assert_eq!(
            encoded.payload,
            vec![
                0x20, 0x65, 0x07, 0xAA, 0xBB, 0xCC, 0x01, 0x46, 0xD0, 0x00, 0x04, 0x01, 0x11, 0x22,
                0x33,
            ]
        );

        // Decode-side truncation and reserved entry-bit errors.
        for (payload, length, minimum) in [
            (vec![0x20], 1, 3),
            (vec![0x20, 0x00], 2, 3),
            (vec![0x20, 0x40, 0x00], 3, 5),
            (vec![0x20, 0x00, 0x00, 0x01, 0x46, 0xD0], 6, 7),
        ] {
            assert!(matches!(
                CtaDataBlock { tag: 7, payload }.view(),
                Err(ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag: 0x20,
                    length: actual,
                    minimum: actual_min,
                }) if actual == length && actual_min == minimum
            ));
        }
        assert!(matches!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x20, 0x00, 0x00, 0x23],
            }
            .view(),
            Err(ExtensionError::InvalidCtaInfoFrameEntry {
                offset: 3,
                reason: "entry payload-size bits are not zero",
            })
        ));

        // Encoder validation.
        let base = CtaInfoFrameDataBlock {
            vsif_count: 0,
            header: Vec::new(),
            entries: Vec::new(),
            raw: vec![0x20, 0x00, 0x00],
        };
        let encode = |block: CtaInfoFrameDataBlock| {
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::InfoFrameDataBlock(block))
                .to_data_block()
        };
        assert!(matches!(
            encode(CtaInfoFrameDataBlock {
                raw: vec![0x21, 0x00, 0x00],
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                expected_tag: 0x20,
                actual_tag: Some(0x21),
                length: 3,
            })
        ));
        assert!(matches!(
            encode(CtaInfoFrameDataBlock {
                raw: vec![0x20],
                ..base.clone()
            }),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: 1,
                minimum: 3,
            })
        ));
        assert!(matches!(
            encode(CtaInfoFrameDataBlock {
                header: vec![0; 8],
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "header_length",
                value: 8,
                maximum: 7,
            })
        ));
        assert!(matches!(
            encode(CtaInfoFrameDataBlock {
                entries: vec![CtaInfoFrameEntry {
                    info_frame_type: 32,
                    oui: None,
                    raw: vec![32],
                }],
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "info_frame_type",
                value: 32,
                maximum: 31,
            })
        ));
        assert!(matches!(
            encode(CtaInfoFrameDataBlock {
                entries: vec![CtaInfoFrameEntry {
                    info_frame_type: 1,
                    oui: None,
                    raw: vec![1],
                }],
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaVendorField { field: "oui" })
        ));
        assert!(matches!(
            encode(CtaInfoFrameDataBlock {
                entries: vec![CtaInfoFrameEntry {
                    info_frame_type: 2,
                    oui: Some([0x11, 0x22, 0x33]),
                    raw: vec![2],
                }],
                ..base
            }),
            Err(ExtensionWriteError::InvalidCtaVendorField { field: "oui" })
        ));
    }

    #[test]
    fn cta_hdmi_forum_sink_capability_roundtrip_and_errors() {
        // Real Vizio SCDB: version 1, 600 MHz, SCDC, ALLM, VRR 40-60 Hz.
        let block = CtaDataBlock {
            tag: 7,
            payload: vec![0x79, 0x00, 0x00, 0x01, 0x78, 0x80, 0x00, 0x02, 0x28, 0x3C],
        };
        let view = block.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSinkCapability(scdb)) =
            &view
        else {
            panic!("expected HdmiForumSinkCapability view");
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
        assert_eq!(scdb.dsc_max_slices, None);
        assert_eq!(scdb.dsc_total_chunk_kbytes, None);
        assert_eq!(scdb.raw, block.payload);
        assert_eq!(view.to_data_block().unwrap(), block);

        // Real 13-byte Vizio SCDB with DSC fields present.
        let full = CtaDataBlock {
            tag: 7,
            payload: vec![
                0x79, 0x00, 0x00, 0x01, 0x00, 0x00, 0x08, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00,
            ],
        };
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSinkCapability(scdb)) =
            full.view().unwrap()
        else {
            panic!("expected HdmiForumSinkCapability view");
        };
        assert_eq!(scdb.max_tmds_character_rate_mhz, None);
        assert_eq!(scdb.max_frl_rate, Some(0));
        assert_eq!(scdb.deep_color_420_flags, 0x08);
        assert_eq!(scdb.vrr_min_hz, None);
        assert_eq!(scdb.vrr_max_hz, None);
        assert_eq!(scdb.dsc_flags, Some(0));
        assert_eq!(scdb.dsc_max_slices, Some(0));
        assert_eq!(scdb.dsc_total_chunk_kbytes, Some(0));
        let encoded =
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSinkCapability(scdb))
                .to_data_block()
                .unwrap();
        assert_eq!(encoded, full);

        // Editing every field preserves reserved bytes 1..2.
        let raw_block = CtaDataBlock {
            tag: 7,
            payload: vec![
                0x79, 0xAA, 0xBB, 0x01, 0x00, 0x00, 0x00, 0x02, 0x30, 0x3C, 0x00, 0x00, 0x00,
            ],
        };
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSinkCapability(
            mut edited,
        )) = raw_block.view().unwrap()
        else {
            panic!("expected HdmiForumSinkCapability view");
        };
        assert_eq!(edited.vrr_min_hz, Some(48));
        assert_eq!(edited.vrr_max_hz, Some(60));
        assert_eq!(edited.dsc_flags, Some(0));
        edited.version = 2;
        edited.max_tmds_character_rate_mhz = Some(600);
        edited.scdc_flags = 0x80;
        edited.max_frl_rate = Some(6);
        edited.deep_color_420_flags = 0x08;
        edited.vrr_flags = Some(0x03);
        edited.vrr_min_hz = Some(48);
        edited.vrr_max_hz = Some(144);
        edited.dsc_flags = Some(0x80);
        edited.dsc_max_slices = Some(0x28);
        edited.dsc_total_chunk_kbytes = Some(0x3C);
        let encoded =
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSinkCapability(edited))
                .to_data_block()
                .unwrap();
        assert_eq!(
            encoded.payload,
            vec![
                0x79, 0xAA, 0xBB, 0x02, 0x78, 0x80, 0x68, 0x03, 0x30, 0x90, 0x80, 0x28, 0x3C,
            ]
        );

        // VRRmax uses two high bits from byte 8 and one full byte from byte 9.
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSinkCapability(mut wide)) =
            encoded.view().unwrap()
        else {
            panic!("expected HdmiForumSinkCapability view");
        };
        wide.vrr_max_hz = Some(300);
        let encoded =
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSinkCapability(wide))
                .to_data_block()
                .unwrap();
        assert_eq!(encoded.payload[8], 0x70);
        assert_eq!(encoded.payload[9], 0x2C);
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSinkCapability(scdb)) =
            encoded.view().unwrap()
        else {
            panic!("expected HdmiForumSinkCapability view");
        };
        assert_eq!(scdb.vrr_min_hz, Some(48));
        assert_eq!(scdb.vrr_max_hz, Some(300));

        // Decode-side truncation.
        assert!(matches!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x79, 0x00, 0x00, 0x01, 0x00, 0x00],
            }
            .view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x79,
                length: 6,
                minimum: 7,
            })
        ));

        // Encoder validation.
        let base = CtaHdmiForumSinkCapability {
            version: 1,
            max_tmds_character_rate_mhz: None,
            scdc_flags: 0,
            max_frl_rate: Some(0),
            deep_color_420_flags: 0,
            vrr_flags: None,
            vrr_min_hz: None,
            vrr_max_hz: None,
            dsc_flags: None,
            dsc_max_slices: None,
            dsc_total_chunk_kbytes: None,
            raw: vec![0x79, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00],
        };
        let encode = |block: CtaHdmiForumSinkCapability| {
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSinkCapability(block))
                .to_data_block()
        };
        assert!(matches!(
            encode(CtaHdmiForumSinkCapability {
                raw: vec![0x78, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00],
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                expected_tag: 0x79,
                actual_tag: Some(0x78),
                length: 7,
            })
        ));
        assert!(matches!(
            encode(CtaHdmiForumSinkCapability {
                raw: vec![0x79, 0x00, 0x00],
                ..base.clone()
            }),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: 3,
                minimum: 7,
            })
        ));
        assert!(matches!(
            encode(CtaHdmiForumSinkCapability {
                max_tmds_character_rate_mhz: Some(123),
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaVendorRate {
                field: "max_tmds_character_rate_mhz",
                value: 123,
            })
        ));
        assert!(matches!(
            encode(CtaHdmiForumSinkCapability {
                max_frl_rate: Some(7),
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "max_frl_rate",
                value: 7,
                maximum: 6,
            })
        ));
        assert!(matches!(
            encode(CtaHdmiForumSinkCapability {
                max_frl_rate: None,
                raw: vec![
                    0x79, 0x00, 0x00, 0x01, 0x00, 0x00, 0x20, 0x00, 0, 0, 0, 0, 0
                ],
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaVendorField {
                field: "max_frl_rate",
            })
        ));
        assert!(matches!(
            encode(CtaHdmiForumSinkCapability {
                deep_color_420_flags: 0x10,
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "deep_color_420_flags",
                value: 0x10,
                maximum: 0x0F,
            })
        ));
        assert!(matches!(
            encode(CtaHdmiForumSinkCapability {
                vrr_flags: Some(0x02),
                ..base.clone()
            }),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: 7,
                minimum: 8,
            })
        ));
        assert!(matches!(
            encode(CtaHdmiForumSinkCapability {
                vrr_flags: None,
                raw: vec![
                    0x79, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02, 0, 0, 0, 0, 0
                ],
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaVendorField { field: "vrr_flags" })
        ));
        assert!(matches!(
            encode(CtaHdmiForumSinkCapability {
                vrr_min_hz: Some(64),
                raw: vec![0x79, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "vrr_min_hz",
                value: 64,
                maximum: 63,
            })
        ));
        assert!(matches!(
            encode(CtaHdmiForumSinkCapability {
                vrr_max_hz: Some(1024),
                raw: vec![0x79, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaVendorField {
                field: "vrr_max_hz",
            })
        ));
        assert!(matches!(
            encode(CtaHdmiForumSinkCapability {
                vrr_min_hz: Some(60),
                vrr_max_hz: Some(40),
                raw: vec![0x79, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidRefreshRateRange {
                min_refresh_hz: 60,
                max_refresh_hz: 40,
            })
        ));
        // Optional fields require their byte in raw.
        for (raw, patch, length, minimum) in [
            (vec![0x79, 0, 0, 1, 0, 0, 0, 0], 0u8, 8, 9),
            (vec![0x79, 0, 0, 1, 0, 0, 0, 0, 0], 1, 9, 10),
            (vec![0x79, 0, 0, 1, 0, 0, 0, 0, 0, 0], 2, 10, 11),
            (vec![0x79, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0], 3, 11, 12),
            (vec![0x79, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0], 4, 12, 13),
        ] {
            let mut block = base.clone();
            block.raw = raw;
            match patch {
                0 => block.vrr_min_hz = Some(48),
                1 => block.vrr_max_hz = Some(60),
                2 => block.dsc_flags = Some(0x80),
                3 => block.dsc_max_slices = Some(0x28),
                _ => block.dsc_total_chunk_kbytes = Some(0x3C),
            }
            assert!(matches!(
                encode(block),
                Err(ExtensionWriteError::CtaPayloadTooShort {
                    tag: 7,
                    length: actual,
                    minimum: actual_min,
                }) if actual == length && actual_min == minimum
            ));
        }
    }

    #[test]
    fn hdmi_forum_modern_features_and_short_vsdb_roundtrip() {
        // 1. Short HDMI 2.0 HF-VSDB (8 bytes)
        let short_payload = vec![0xD8, 0x5D, 0xC4, 1, 120, 0xDC, 0x00, 0x01];
        let short_block = CtaDataBlock {
            tag: 3,
            payload: short_payload.clone(),
        };
        let short_view = short_block.view().unwrap();
        let CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::HdmiForum {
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
        }) = &short_view
        else {
            panic!("expected HdmiForum view");
        };
        assert_eq!(*version, 1);
        assert_eq!(*max_tmds_character_rate_mhz, Some(600));
        assert_eq!(*scdc_flags, 0xDC);
        assert_eq!(*max_frl_rate, Some(0));
        assert_eq!(*deep_color_420_flags, 0x00);
        assert_eq!(*vrr_flags, Some(0x01));
        assert_eq!(*vrr_min_hz, None);
        assert_eq!(*vrr_max_hz, None);
        assert_eq!(*dsc_flags, None);
        assert_eq!(*dsc_max_slices, None);
        assert_eq!(*dsc_total_chunk_kbytes, None);
        assert_eq!(*raw, short_payload);

        // Lossless round-trip of short HF-VSDB
        let encoded_short = short_view.to_data_block().unwrap();
        assert_eq!(encoded_short.payload, short_payload);

        // 2. Full HDMI 2.1 HF-VSDB (14 bytes)
        // Byte 0..2: 0xD8, 0x5D, 0xC4
        // Byte 3: version 1
        // Byte 4: TMDS character rate 600 MHz (0x78 = 120)
        // Byte 5: SCDC 0xDC
        // Byte 6: FRL 6 (0x60) + DC 4:2:0 flags 0x07 (30, 36, 48 bit)
        // Byte 7: ALLM + FVA + Cinema VRR (0b0001_0110: ALLM bit 1, FVA bit 2, Cinema VRR bit 4)
        // Byte 8: VRR min 48 Hz (0x30) + VRR max upper 0
        // Byte 9: VRR max lower 144 (0x90)
        // Byte 10: DSC 1.2 flags (0x87)
        // Byte 11: DSC max slices (0x44: 4 slices, FRL 4)
        // Byte 12: DSC total chunk kbytes (0x10: 16 KB)
        let full_payload = vec![
            0xD8,
            0x5D,
            0xC4,
            1,
            120,
            0xDC,
            0x67,
            0b0001_0110,
            0x30,
            0x90,
            0x87,
            0x44,
            0x10,
        ];
        let full_block = CtaDataBlock {
            tag: 3,
            payload: full_payload.clone(),
        };
        let full_view = full_block.view().unwrap();
        let CtaDataBlockView::VendorSpecific(full_vsdb) = full_view.clone() else {
            panic!("expected HdmiForum view");
        };
        assert!(full_vsdb.is_allm_supported());
        assert!(full_vsdb.is_fva_supported());
        assert!(full_vsdb.is_cinema_vrr_supported());
        if let CtaVendorSpecificBlock::HdmiForum {
            max_frl_rate,
            vrr_min_hz,
            vrr_max_hz,
            dsc_flags,
            ..
        } = &full_vsdb
        {
            assert_eq!(*max_frl_rate, Some(6));
            assert_eq!(*vrr_min_hz, Some(48));
            assert_eq!(*vrr_max_hz, Some(144));
            assert_eq!(*dsc_flags, Some(0x87));
        }

        // Lossless round-trip of full HF-VSDB
        let encoded_full = full_view.to_data_block().unwrap();
        assert_eq!(encoded_full.payload, full_payload);

        // Modifying fields updates encoded bytes
        let mut modified = full_vsdb.clone();
        if let CtaVendorSpecificBlock::HdmiForum {
            max_frl_rate,
            vrr_max_hz,
            ..
        } = &mut modified
        {
            *max_frl_rate = Some(5);
            *vrr_max_hz = Some(240);
        }
        let modified_encoded = CtaDataBlockView::VendorSpecific(modified)
            .to_data_block()
            .unwrap();
        assert_eq!(modified_encoded.payload[6], 0x57);
        assert_eq!(modified_encoded.payload[8], 0x30); // upper 2 bits of 240 is 0
        assert_eq!(modified_encoded.payload[9], 240); // 0xF0

        // Rejection tests: FRL > 6
        let mut invalid_frl = full_vsdb.clone();
        if let CtaVendorSpecificBlock::HdmiForum { max_frl_rate, .. } = &mut invalid_frl {
            *max_frl_rate = Some(7);
        }
        assert!(matches!(
            CtaDataBlockView::VendorSpecific(invalid_frl).to_data_block(),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "max_frl_rate",
                value: 7,
                maximum: 6
            })
        ));

        // Rejection tests: VRR min > max
        let mut invalid_vrr = full_vsdb.clone();
        if let CtaVendorSpecificBlock::HdmiForum {
            vrr_min_hz,
            vrr_max_hz,
            ..
        } = &mut invalid_vrr
        {
            *vrr_min_hz = Some(60);
            *vrr_max_hz = Some(48);
        }
        assert!(matches!(
            CtaDataBlockView::VendorSpecific(invalid_vrr).to_data_block(),
            Err(ExtensionWriteError::InvalidRefreshRateRange {
                min_refresh_hz: 60,
                max_refresh_hz: 48
            })
        ));
    }

    #[test]
    fn cta_header_and_dtds_decode_correctly() {
        let mut raw = [0u8; 128];
        raw[0] = 0x02; // CTA tag
        raw[1] = 0x03; // Revision 3
        raw[2] = 0x06; // DTD offset at byte 6
        raw[3] = 0xF2; // underscan=1, basic_audio=1, ycbcr_444=1, ycbcr_422=1, native_dtd_count=2

        // Data block collection at 4..6: e.g. 1-byte Video block (tag 2, length 1 -> header 0x41)
        raw[4] = 0x41;
        raw[5] = 0x10; // VIC 16 (1080p60)

        // DTD at byte 6..24: 1080p60 (1920x1080 @ 60Hz)
        // 148.5 MHz pixel clock -> 14850 = 0x3A02
        raw[6] = 0x02;
        raw[7] = 0x3A;
        raw[8] = 0x80; // HActive[7:0] = 1920 & 0xFF = 0x80
        raw[9] = 0x18; // HBlank[7:0] = 280 & 0xFF = 0x18
        raw[10] = 0x71; // HActive[11:8]=0x7, HBlank[11:8]=0x1
        raw[11] = 0x38; // VActive[7:0] = 1080 & 0xFF = 0x38
        raw[12] = 0x2D; // VBlank[7:0] = 45 & 0xFF = 0x2D
        raw[13] = 0x40; // VActive[11:8]=0x4, VBlank[11:8]=0x0
        raw[14] = 0x58; // HFront=88
        raw[15] = 0x2C; // HSync=44
        raw[16] = 0x45; // VFront=4, VSync=5
        raw[17] = 0x00; // high bits for porches
        raw[18] = 0x00;
        raw[19] = 0x00;
        raw[20] = 0x00;
        raw[21] = 0x00;
        raw[22] = 0x00;
        raw[23] = 0x1E; // separate sync +H +V

        let block = EdidBlock { raw };
        let header = block.cta_header().unwrap();
        assert_eq!(header.revision, 3);
        assert_eq!(header.dtd_offset, 6);
        assert_eq!(header.native_dtd_count, 2);
        assert!(header.underscan);
        assert!(header.basic_audio);
        assert!(header.ycbcr_444);
        assert!(header.ycbcr_422);

        let timings = block.cta_detailed_timings().unwrap();
        assert_eq!(timings.len(), 1);
        assert_eq!(timings[0].h_active, 1920);
        assert_eq!(timings[0].v_active, 1080);
        assert_eq!(timings[0].pixel_clock_khz, 148500);
    }

    #[test]
    fn cta_header_rejects_non_cta_block() {
        let raw = [0u8; 128];
        let block = EdidBlock { raw };
        assert!(matches!(block.cta_header(), Err(ExtensionError::NotCta861)));
        assert!(matches!(
            block.cta_detailed_timings(),
            Err(ExtensionError::NotCta861)
        ));
    }

    #[test]
    fn cta_speaker_allocation_view_decodes_and_rejects_empty() {
        let block = CtaDataBlock {
            tag: 4,
            payload: vec![0x07, 0x05, 0x00], // FL/FR (bit 0), LFE (bit 1), FC (bit 2), FLW/FRW (byte 1 bit 0), TC (byte 1 bit 2)
        };
        match block.view().unwrap() {
            CtaDataBlockView::SpeakerAllocation(spk) => {
                assert!(spk.front_left_right());
                assert!(spk.lfe());
                assert!(spk.front_center());
                assert!(!spk.rear_left_right());
                assert!(spk.front_left_right_wide());
                assert!(spk.top_center());
                assert!(!spk.front_left_right_high());
            }
            other => panic!("expected SpeakerAllocation, got {other:?}"),
        }

        let empty = CtaDataBlock {
            tag: 4,
            payload: vec![],
        };
        assert!(matches!(
            empty.view(),
            Err(ExtensionError::InvalidSpeakerAllocationDataBlockLength { length: 0 })
        ));
    }

    #[test]
    fn cta_colorimetry_and_video_capability_views() {
        // Colorimetry (ext tag 0x05)
        let color_block = CtaDataBlock {
            tag: 7,
            payload: vec![0x05, 0x85, 0x01], // xvYCC601 (bit 0), sYCC601 (bit 2), BT2020RGB (bit 7), md_flags = 1
        };
        match color_block.view().unwrap() {
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::Colorimetry(c)) => {
                assert!(c.xvycc601);
                assert!(!c.xvycc709);
                assert!(c.sycc601);
                assert!(!c.adobe_rgb);
                assert!(c.bt2020_rgb);
                assert_eq!(c.md_flags, 1);
            }
            other => panic!("expected Colorimetry, got {other:?}"),
        }

        // Video Capability (ext tag 0x00)
        let vcap_block = CtaDataBlock {
            tag: 7,
            payload: vec![0x00, 0xE4], // Q=1 (bit 7), QS=1 (bit 6), PT=2 (bits 5..4 = 10), IT=1 (bits 3..2 = 01), CE=0 (bits 1..0 = 00)
        };
        match vcap_block.view().unwrap() {
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VideoCapability(v)) => {
                assert!(v.selectable_quantization_range_rgb);
                assert!(v.selectable_quantization_range_ycc);
                assert_eq!(v.pt_behavior, 2);
                assert_eq!(v.it_behavior, 1);
                assert_eq!(v.ce_behavior, 0);
            }
            other => panic!("expected VideoCapability, got {other:?}"),
        }

        // Truncated extended blocks
        let short_color = CtaDataBlock {
            tag: 7,
            payload: vec![0x05, 0x01], // len 2 < 3
        };
        assert!(matches!(
            short_color.view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x05,
                length: 2,
                minimum: 3
            })
        ));
    }

    #[test]
    fn cta_freesync_and_dolby_vision_vsdb_views() {
        // FreeSync OUI: 0x00001A -> [0x1A, 0x00, 0x00]
        let fs_payload = vec![0x1A, 0x00, 0x00, 0x01, 0x01, 48, 144];
        let fs_block = CtaDataBlock {
            tag: 3,
            payload: fs_payload,
        };
        match fs_block.view().unwrap() {
            CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::AmdFreeSync {
                version,
                min_refresh_hz,
                max_refresh_hz,
                flags,
                ..
            }) => {
                assert_eq!(version, 1);
                assert_eq!(min_refresh_hz, Some(48));
                assert_eq!(max_refresh_hz, Some(144));
                assert_eq!(flags, 1);
            }
            other => panic!("expected AmdFreeSync, got {other:?}"),
        }

        // Dolby Vision OUI: 0x00D046 -> [0x46, 0xD0, 0x00]
        let dv_payload = vec![0x46, 0xD0, 0x00, 0x02, 0x11, 0x22];
        let dv_block = CtaDataBlock {
            tag: 3,
            payload: dv_payload,
        };
        match dv_block.view().unwrap() {
            CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::DolbyVision {
                version,
                ..
            }) => {
                assert_eq!(version, 2);
            }
            other => panic!("expected DolbyVision, got {other:?}"),
        }
    }

    #[test]
    fn freesync_v3_reads_and_writes_ten_bit_max_refresh_rate() {
        let payload = vec![
            0x1A, 0x00, 0x00, // OUI
            0x03, // version 3
            0x00, // flags
            48,   // minimum refresh
            0x00, // legacy maximum refresh (unused for v3)
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // v2 fields
            0x68, // maximum refresh low byte: 0x168 = 360
            0x01, // maximum refresh high bits
        ];
        let block = CtaDataBlock {
            tag: 3,
            payload: payload.clone(),
        };
        let view = block.view().unwrap();
        let CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::AmdFreeSync {
            version,
            min_refresh_hz,
            max_refresh_hz,
            ..
        }) = &view
        else {
            panic!("expected AmdFreeSync view");
        };
        assert_eq!(*version, 3);
        assert_eq!(*min_refresh_hz, Some(48));
        assert_eq!(*max_refresh_hz, Some(360));
        assert_eq!(view.to_data_block().unwrap(), block);

        let mut modified = match view {
            CtaDataBlockView::VendorSpecific(block) => block,
            _ => unreachable!(),
        };
        if let CtaVendorSpecificBlock::AmdFreeSync { max_refresh_hz, .. } = &mut modified {
            *max_refresh_hz = Some(400);
        }
        let encoded = CtaDataBlockView::VendorSpecific(modified)
            .to_data_block()
            .unwrap();
        assert_eq!(encoded.payload[6], 0x00); // legacy byte stays untouched
        assert_eq!(encoded.payload[13], 0x90);
        assert_eq!(encoded.payload[14] & 0x03, 0x01);
    }

    #[test]
    fn constructs_cta_block_from_data_blocks() {
        let blocks = [CtaDataBlock {
            tag: 2,
            payload: vec![16, 31],
        }];
        let block = EdidBlock::from_cta_data_blocks(3, &blocks).unwrap();
        assert_eq!(block.raw[0], 0x02);
        assert_eq!(block.raw[1], 3);
        assert_eq!(block.raw[2], 7);
        assert_eq!(block.cta_data_blocks().unwrap(), blocks);
        assert_eq!(block.validate(), Ok(()));
    }

    #[test]
    fn cta_constructor_zeroes_padding_and_dtd_area() {
        let block = EdidBlock::from_cta_data_blocks(3, &[]).unwrap();
        assert_eq!(&block.raw[4..127], &[0; 123]);
        assert!(block.cta_detailed_timings_flagged().unwrap().is_empty());
    }

    #[test]
    fn constructs_cta_block_with_detailed_timings_and_native_count() {
        let timing = crate::timing::all_presets()[0].clone();
        let block = EdidBlock::from_cta_data_blocks_and_timings(3, &[], &[timing]).unwrap();
        assert_eq!(block.raw[2], 4);
        assert_eq!(block.raw[3] & 0x0F, 1);
        assert_eq!(block.cta_detailed_timings().unwrap().len(), 1);
        assert_eq!(block.validate(), Ok(()));
    }

    #[test]
    fn rejects_cta_dtds_without_space() {
        let timings = (0..7)
            .map(|_| crate::timing::all_presets()[0].clone())
            .collect::<Vec<_>>();
        assert!(matches!(
            EdidBlock::from_cta_data_blocks_and_timings(3, &[], &timings),
            Err(ExtensionWriteError::CtaDtdsTooLong {
                count: 7,
                maximum: 6
            })
        ));
    }

    #[test]
    fn rejects_cta_data_collection_that_cannot_fit() {
        let blocks = vec![
            CtaDataBlock {
                tag: 2,
                payload: vec![0; 31],
            };
            4
        ];
        assert!(matches!(
            EdidBlock::from_cta_data_blocks(3, &blocks),
            Err(ExtensionWriteError::CtaDataBlocksTooLong {
                length: 128,
                maximum: 123
            })
        ));
    }

    #[test]
    fn replaces_cta_data_blocks_and_recomputes_layout() {
        let mut block = EdidBlock::from_cta_data_blocks(
            3,
            &[CtaDataBlock {
                tag: 2,
                payload: vec![16],
            }],
        )
        .unwrap();
        block
            .replace_cta_data_blocks(&[CtaDataBlock {
                tag: 1,
                payload: vec![0x09, 0x07, 0x07],
            }])
            .unwrap();
        assert_eq!(block.raw[2], 8);
        assert_eq!(block.cta_data_blocks().unwrap()[0].tag, 1);
        assert_eq!(block.validate(), Ok(()));
    }
    #[test]
    fn encodes_raw_cta_data_block_header_and_payload() {
        let block = CtaDataBlock {
            tag: 2,
            payload: vec![16, 31],
        };
        assert_eq!(block.encode().unwrap(), vec![0x42, 16, 31]);
    }
    #[test]
    fn encodes_lossless_cta_typed_views() {
        let video = CtaDataBlockView::Video {
            modes: vec![
                CtaVideoMode {
                    vic: 16,
                    native: true,
                },
                CtaVideoMode {
                    vic: 31,
                    native: false,
                },
            ],
        };
        assert_eq!(
            video.to_data_block().unwrap(),
            CtaDataBlock {
                tag: 2,
                payload: vec![0x90, 31]
            }
        );

        let audio = CtaDataBlockView::Audio {
            descriptors: vec![CtaAudioDescriptor {
                format: 1,
                channels: 2,
                sample_rates: 0x07,
                format_specific: 0x10,
            }],
        };
        assert_eq!(
            audio.to_data_block().unwrap(),
            CtaDataBlock {
                tag: 1,
                payload: vec![0x09, 0x07, 0x10]
            }
        );

        let unknown = CtaDataBlockView::Unknown {
            tag: 5,
            payload: vec![1, 2, 3],
        };
        assert_eq!(
            unknown.to_data_block().unwrap(),
            CtaDataBlock {
                tag: 5,
                payload: vec![1, 2, 3]
            }
        );

        let vendor = CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::Other {
            oui: [0xAA, 0xBB, 0xCC],
            payload: vec![0x11, 0x22],
        });
        assert_eq!(
            vendor.to_data_block().unwrap(),
            CtaDataBlock {
                tag: 3,
                payload: vec![0xAA, 0xBB, 0xCC, 0x11, 0x22],
            }
        );

        let extended = CtaDataBlockView::Extended(CtaExtendedDataBlockView::Unknown {
            extended_tag: 0x1A,
            payload: vec![0x01, 0x02],
        });
        assert_eq!(
            extended.to_data_block().unwrap(),
            CtaDataBlock {
                tag: 7,
                payload: vec![0x1A, 0x01, 0x02]
            }
        );
    }
    #[test]
    fn cta_colorimetry_preserves_byte2_flags_and_exposes_helpers() {
        let block = CtaDataBlock {
            tag: 7,
            payload: vec![0x05, 0xC2, 0x81],
        };
        let view = block.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::Colorimetry(colorimetry)) = &view
        else {
            panic!("expected Colorimetry view");
        };
        assert!(colorimetry.xvycc709);
        assert!(colorimetry.bt2020_ycc);
        assert!(colorimetry.bt2020_rgb);
        assert_eq!(colorimetry.md_flags, 0x81);
        assert!(colorimetry.supports_gamut_boundary_p0());
        assert!(colorimetry.supports_st2113_rgb());
        assert!(!colorimetry.supports_default());
        assert!(!colorimetry.supports_srgb());
        assert!(!colorimetry.supports_ictcp());
        assert_eq!(view.to_data_block().unwrap(), block);

        let mut edited = *colorimetry;
        edited.md_flags = 0x70;
        assert!(edited.supports_default());
        assert!(edited.supports_srgb());
        assert!(edited.supports_ictcp());
        let encoded = CtaDataBlockView::Extended(CtaExtendedDataBlockView::Colorimetry(edited))
            .to_data_block()
            .unwrap();
        assert_eq!(encoded.payload, vec![0x05, 0xC2, 0x70]);
    }

    #[test]
    fn cta_video_format_preference_classifies_and_roundtrips_svrs() {
        // Real Philips PHL0000 payload: VIC 97, 93, 95, 16.
        let block = CtaDataBlock {
            tag: 7,
            payload: vec![0x0D, 0x61, 0x5D, 0x5F, 0x10],
        };
        let view = block.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VideoFormatPreference(pref)) =
            &view
        else {
            panic!("expected VideoFormatPreference view");
        };
        assert_eq!(
            pref.references(),
            vec![
                CtaVideoFormatPreferenceReference::Vic(97),
                CtaVideoFormatPreferenceReference::Vic(93),
                CtaVideoFormatPreferenceReference::Vic(95),
                CtaVideoFormatPreferenceReference::Vic(16),
            ]
        );
        assert_eq!(view.to_data_block().unwrap(), block);

        // DTD reference, reserved values, and the upper VIC range.
        let mixed = CtaDataBlock {
            tag: 7,
            payload: vec![0x0D, 0x81, 0x90, 0xC1, 0xFE, 0x00],
        };
        let mixed_view = mixed.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VideoFormatPreference(pref)) =
            &mixed_view
        else {
            panic!("expected VideoFormatPreference view");
        };
        assert_eq!(
            pref.references(),
            vec![
                CtaVideoFormatPreferenceReference::Dtd(1),
                CtaVideoFormatPreferenceReference::Dtd(16),
                CtaVideoFormatPreferenceReference::Vic(193),
                CtaVideoFormatPreferenceReference::Reserved(0xFE),
                CtaVideoFormatPreferenceReference::Reserved(0x00),
            ]
        );
        assert_eq!(mixed_view.to_data_block().unwrap(), mixed);

        // Encoder reconstructs from SVRs and rejects an empty SVR list.
        let created = CtaDataBlockView::Extended(CtaExtendedDataBlockView::VideoFormatPreference(
            CtaVideoFormatPreference {
                svrs: vec![0x10, 0x81],
            },
        ))
        .to_data_block()
        .unwrap();
        assert_eq!(
            created,
            CtaDataBlock {
                tag: 7,
                payload: vec![0x0D, 0x10, 0x81],
            }
        );
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VideoFormatPreference(
                CtaVideoFormatPreference { svrs: vec![] }
            ))
            .to_data_block(),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: 1,
                minimum: 2
            })
        ));
        assert!(matches!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x0D],
            }
            .view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x0D,
                length: 1,
                minimum: 2
            })
        ));
    }

    #[test]
    fn cta_hdmi_audio_decodes_descriptors_allocation_and_roundtrips() {
        // Real TCL TCL5655 payload.
        let block = CtaDataBlock {
            tag: 7,
            payload: vec![
                0x12, 0x04, 0x02, 0x01, 0x0B, 0x03, 0x01, 0x01, 0x0B, 0x03, 0x01, 0x0F, 0x00, 0x00,
                0x10,
            ],
        };
        let view = block.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(audio)) = &view else {
            panic!("expected HdmiAudio view");
        };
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
        assert_eq!(audio.descriptors_3d[0].lpcm_sample_size_bits(), &[16]);
        assert!(audio.descriptors_3d[0].supports_sample_rate(32));
        assert!(audio.descriptors_3d[0].supports_sample_rate(44));
        assert!(!audio.descriptors_3d[0].supports_sample_rate(48));
        assert_eq!(view.to_data_block().unwrap(), block);

        // Edit stream flags, channel counts, and layout; reserved bits survive.
        let mut edited = audio.clone();
        edited.max_streams = 3;
        edited.ms_non_mixed = false;
        edited.descriptors_3d[0].channels = 16;
        edited.descriptors_3d[1].channels = 16;
        edited.speaker_allocation_3d.as_mut().unwrap().layout = CtaHdmiAudio3dLayout::Layout22_2;
        let encoded = CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(edited))
            .to_data_block()
            .unwrap();
        assert_eq!(
            encoded.payload,
            vec![
                0x12, 0x02, 0x02, 0x01, 0x0F, 0x03, 0x01, 0x01, 0x0F, 0x03, 0x01, 0x0F, 0x00, 0x00,
                0x20,
            ]
        );

        // Reserved bits in the flags, count, descriptor, and allocation bytes survive.
        let reserved = CtaDataBlock {
            tag: 7,
            payload: vec![
                0x12, 0xFC, 0xFA, 0xF1, 0xEB, 0x83, 0x41, 0xF1, 0x0B, 0x03, 0x01, 0x0F, 0x00, 0x00,
                0x3F,
            ],
        };
        let reserved_view = reserved.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(audio)) = &reserved_view
        else {
            panic!("expected HdmiAudio view");
        };
        assert_eq!(audio.max_streams, 1);
        assert!(audio.ms_non_mixed);
        assert_eq!(audio.descriptors_3d.len(), 2);
        assert_eq!(audio.descriptors_3d[0].format, 1);
        assert_eq!(audio.descriptors_3d[0].channels, 12);
        assert_eq!(audio.descriptors_3d[0].sample_rates, 0x03);
        assert_eq!(
            audio.speaker_allocation_3d.unwrap().layout,
            CtaHdmiAudio3dLayout::Layout30_2
        );
        assert_eq!(reserved_view.to_data_block().unwrap(), reserved);

        // No descriptors means no speaker allocation; extra trailing bytes survive.
        let no_descriptors = CtaDataBlock {
            tag: 7,
            payload: vec![0x12, 0x00, 0x00, 0xAA, 0xBB],
        };
        let no_descriptors_view = no_descriptors.view().unwrap();
        assert_eq!(no_descriptors_view.to_data_block().unwrap(), no_descriptors);

        // Truncated blocks.
        assert!(matches!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x12, 0x04],
            }
            .view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x12,
                length: 2,
                minimum: 3
            })
        ));
        assert!(matches!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x12, 0x04, 0x02, 0x01, 0x0B, 0x03, 0x01],
            }
            .view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x12,
                length: 7,
                minimum: 15
            })
        ));
        assert!(matches!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x12, 0x04, 0x01, 0x01, 0x0B, 0x03, 0x01, 0x0F, 0x00, 0x00],
            }
            .view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x12,
                length: 10,
                minimum: 11
            })
        ));
    }

    #[test]
    fn cta_hdmi_audio_encoder_rejects_invalid_fields_and_layouts() {
        let base = CtaDataBlock {
            tag: 7,
            payload: vec![
                0x12, 0x04, 0x02, 0x01, 0x0B, 0x03, 0x01, 0x01, 0x0B, 0x03, 0x01, 0x0F, 0x00, 0x00,
                0x10,
            ],
        };
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(audio)) =
            base.view().unwrap()
        else {
            panic!("expected HdmiAudio view");
        };

        let mut invalid = audio.clone();
        invalid.max_streams = 0;
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(invalid))
                .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaHdmiAudioStreamCount { count: 0 })
        ));

        let mut invalid = audio.clone();
        invalid.max_streams = 5;
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(invalid))
                .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaHdmiAudioStreamCount { count: 5 })
        ));

        let mut invalid = audio.clone();
        invalid.descriptors_3d.resize(
            8,
            CtaAudioDescriptor {
                format: 1,
                channels: 2,
                sample_rates: 1,
                format_specific: 0,
            },
        );
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(invalid))
                .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaHdmiAudioDescriptorCount { count: 8 })
        ));

        let mut invalid = audio.clone();
        invalid.descriptors_3d[0].format = 0;
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(invalid))
                .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaAudioFormat {
                index: 0,
                format: 0
            })
        ));

        let mut invalid = audio.clone();
        invalid.descriptors_3d[0].format = 16;
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(invalid))
                .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaAudioFormat {
                index: 0,
                format: 16
            })
        ));

        let mut invalid = audio.clone();
        invalid.descriptors_3d[0].channels = 0;
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(invalid))
                .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaHdmiAudio3dChannels {
                index: 0,
                channels: 0
            })
        ));

        let mut invalid = audio.clone();
        invalid.descriptors_3d[0].channels = 33;
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(invalid))
                .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaHdmiAudio3dChannels {
                index: 0,
                channels: 33
            })
        ));

        let mut invalid = audio.clone();
        invalid.descriptors_3d[0].sample_rates = 0x80;
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(invalid))
                .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaAudioSampleRates {
                index: 0,
                sample_rates: 0x80
            })
        ));

        let mut invalid = audio.clone();
        invalid.speaker_allocation_3d.as_mut().unwrap().layout =
            CtaHdmiAudio3dLayout::Reserved(0x10);
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(invalid))
                .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "hdmi_audio_3d_layout",
                value: 0x10,
                maximum: 0x0F
            })
        ));

        let mut invalid = audio.clone();
        invalid.speaker_allocation_3d = None;
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(invalid))
                .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaHdmiAudioLayout)
        ));

        let mut invalid = audio.clone();
        invalid.descriptors_3d.clear();
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(invalid))
                .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaHdmiAudioLayout)
        ));

        let mut invalid = audio.clone();
        invalid.raw = vec![0x11, 0x04, 0x00];
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(invalid))
                .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                expected_tag: 0x12,
                actual_tag: Some(0x11),
                ..
            })
        ));

        let mut invalid = audio.clone();
        invalid.raw = vec![0x12, 0x04];
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiAudio(invalid))
                .to_data_block(),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: 2,
                minimum: 3
            })
        ));
    }

    #[test]
    fn encodes_cta_speaker_colorimetry_and_video_capability_views() {
        let speaker = CtaDataBlockView::SpeakerAllocation(CtaSpeakerAllocation {
            raw_mask: [0x07, 0x05, 0x01],
        });
        assert_eq!(
            speaker.to_data_block().unwrap(),
            CtaDataBlock {
                tag: 4,
                payload: vec![0x07, 0x05, 0x01],
            }
        );

        let colorimetry =
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::Colorimetry(CtaColorimetry {
                xvycc601: true,
                xvycc709: false,
                sycc601: true,
                adobe_ycc601: false,
                adobe_rgb: true,
                bt2020_cycc: false,
                bt2020_ycc: true,
                bt2020_rgb: true,
                md_flags: 2,
            }));
        assert_eq!(
            colorimetry.to_data_block().unwrap(),
            CtaDataBlock {
                tag: 7,
                payload: vec![0x05, 0xD5, 0x02],
            }
        );

        let capability = CtaDataBlockView::Extended(CtaExtendedDataBlockView::VideoCapability(
            CtaVideoCapability {
                selectable_quantization_range_rgb: true,
                selectable_quantization_range_ycc: false,
                pt_behavior: 2,
                it_behavior: 1,
                ce_behavior: 3,
            },
        ));
        assert_eq!(
            capability.to_data_block().unwrap(),
            CtaDataBlock {
                tag: 7,
                payload: vec![0x00, 0xA7],
            }
        );
    }
    #[test]
    fn encodes_hdr_static_metadata_and_preserves_extra_raw_bytes() {
        let hdr = CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdrStaticMetadata {
            eotf_flags: 0x07,
            metadata_descriptor_flags: 0x01,
            max_luminance: Some(0x40),
            max_frame_average_luminance: Some(0x20),
            min_luminance: Some(0x01),
            raw: vec![0x06, 0x07, 0x01, 0x40, 0x20, 0x01, 0xAA],
        });
        assert_eq!(
            hdr.to_data_block().unwrap(),
            CtaDataBlock {
                tag: 7,
                payload: vec![0x06, 0x07, 0x01, 0x40, 0x20, 0x01, 0xAA],
            }
        );
    }

    #[test]
    fn typed_cta_encoders_roundtrip_through_views() {
        let views = [
            CtaDataBlockView::Video {
                modes: vec![CtaVideoMode {
                    vic: 16,
                    native: true,
                }],
            },
            CtaDataBlockView::Audio {
                descriptors: vec![CtaAudioDescriptor {
                    format: 1,
                    channels: 2,
                    sample_rates: 0x07,
                    format_specific: 0x10,
                }],
            },
            CtaDataBlockView::SpeakerAllocation(CtaSpeakerAllocation {
                raw_mask: [0x07, 0x05, 0x01],
            }),
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::Colorimetry(CtaColorimetry {
                xvycc601: true,
                xvycc709: false,
                sycc601: true,
                adobe_ycc601: false,
                adobe_rgb: true,
                bt2020_cycc: false,
                bt2020_ycc: true,
                bt2020_rgb: true,
                md_flags: 2,
            })),
        ];
        for view in views {
            let encoded = view.to_data_block().unwrap();
            assert_eq!(encoded.view().unwrap(), view);
        }
    }
    #[test]
    fn encodes_known_vendor_views_losslessly_and_writes_typed_fields() {
        let source_blocks = [
            CtaDataBlock {
                tag: 3,
                payload: vec![0x03, 0x0C, 0x00, 0x10, 0x00, 0x38, 0x3C, 0x20, 0xAA],
            },
            CtaDataBlock {
                tag: 3,
                payload: vec![0xD8, 0x5D, 0xC4, 1, 0x78, 0xDC, 0x00, 0x01, 0xBB],
            },
            CtaDataBlock {
                tag: 3,
                payload: vec![0x1A, 0x00, 0x00, 1, 48, 144, 1, 0xCC],
            },
            CtaDataBlock {
                tag: 3,
                payload: vec![0x46, 0xD0, 0x00, 2, 0x11, 0x22, 0xDD],
            },
        ];
        for source in &source_blocks {
            let view = source.view().unwrap();
            assert_eq!(view.to_data_block().unwrap(), source.clone());
        }

        let mut hdmi14b = match source_blocks[0].view().unwrap() {
            CtaDataBlockView::VendorSpecific(block) => block,
            other => panic!("unexpected view: {other:?}"),
        };
        if let CtaVendorSpecificBlock::Hdmi14b {
            physical_address,
            max_tmds_clock_mhz,
            deep_color_flags,
            feature_flags,
            ..
        } = &mut hdmi14b
        {
            *physical_address = [0x20, 0x01];
            *max_tmds_clock_mhz = Some(400);
            *deep_color_flags = 0x70;
            *feature_flags = 0x40;
        }
        let encoded = CtaDataBlockView::VendorSpecific(hdmi14b)
            .to_data_block()
            .unwrap();
        assert_eq!(&encoded.payload[3..8], &[0x20, 0x01, 0x70, 0x50, 0x40]);

        let mut forum = match source_blocks[1].view().unwrap() {
            CtaDataBlockView::VendorSpecific(block) => block,
            other => panic!("unexpected view: {other:?}"),
        };
        if let CtaVendorSpecificBlock::HdmiForum {
            version,
            max_tmds_character_rate_mhz,
            scdc_flags,
            deep_color_420_flags,
            ..
        } = &mut forum
        {
            *version = 2;
            *max_tmds_character_rate_mhz = Some(700);
            *scdc_flags = 0xAA;
            *deep_color_420_flags = 0x02;
        }
        let encoded = CtaDataBlockView::VendorSpecific(forum)
            .to_data_block()
            .unwrap();
        assert_eq!(&encoded.payload[3..8], &[2, 0x8C, 0xAA, 0x02, 0x01]);

        let mut freesync = match source_blocks[2].view().unwrap() {
            CtaDataBlockView::VendorSpecific(block) => block,
            other => panic!("unexpected view: {other:?}"),
        };
        if let CtaVendorSpecificBlock::AmdFreeSync {
            version,
            min_refresh_hz,
            max_refresh_hz,
            flags,
            ..
        } = &mut freesync
        {
            *version = 2;
            *min_refresh_hz = Some(50);
            *max_refresh_hz = Some(165);
            *flags = 2;
        }
        let encoded = CtaDataBlockView::VendorSpecific(freesync)
            .to_data_block()
            .unwrap();
        assert_eq!(&encoded.payload[3..7], &[2, 2, 50, 165]);

        let mut dolby = match source_blocks[3].view().unwrap() {
            CtaDataBlockView::VendorSpecific(block) => block,
            other => panic!("unexpected view: {other:?}"),
        };
        if let CtaVendorSpecificBlock::DolbyVision { version, .. } = &mut dolby {
            *version = 3;
        }
        let encoded = CtaDataBlockView::VendorSpecific(dolby)
            .to_data_block()
            .unwrap();
        assert_eq!(encoded.payload, vec![0x46, 0xD0, 0x00, 3, 0x11, 0x22, 0xDD]);
    }
    #[test]
    fn validates_hdr_raw_prefix_and_drops_removed_luminance_bytes() {
        let malformed = CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdrStaticMetadata {
            eotf_flags: 0,
            metadata_descriptor_flags: 0,
            max_luminance: None,
            max_frame_average_luminance: None,
            min_luminance: None,
            raw: vec![0x05, 0x01, 0x02],
        });
        assert!(matches!(
            malformed.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                expected_tag: 0x06,
                actual_tag: Some(0x05),
                length: 3
            })
        ));

        let removed = CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdrStaticMetadata {
            eotf_flags: 0x07,
            metadata_descriptor_flags: 0x01,
            max_luminance: None,
            max_frame_average_luminance: Some(0x20),
            min_luminance: Some(0x01),
            raw: vec![0x06, 0x07, 0x01, 0x40, 0x20, 0x01, 0xAA],
        });
        assert!(matches!(
            removed.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaHdrLuminanceOrder)
        ));

        let retained = CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdrStaticMetadata {
            eotf_flags: 0x07,
            metadata_descriptor_flags: 0x01,
            max_luminance: None,
            max_frame_average_luminance: None,
            min_luminance: None,
            raw: vec![0x06, 0x07, 0x01, 0x40, 0x20, 0x01, 0xAA],
        });
        assert!(matches!(
            retained.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaHdrRawTail)
        ));
    }

    #[test]
    fn rejects_malformed_known_vendor_encoder_inputs() {
        let short = CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::Hdmi14b {
            physical_address: [1, 0],
            max_tmds_clock_mhz: None,
            deep_color_flags: 0,
            feature_flags: 0,
            raw: vec![0x03, 0x0C, 0x00],
        });
        assert!(matches!(
            short.to_data_block(),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 3,
                length: 3,
                minimum: 5
            })
        ));
        let default_valued_tail =
            CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::Hdmi14b {
                physical_address: [0x10, 0],
                max_tmds_clock_mhz: None,
                deep_color_flags: 0,
                feature_flags: 0,
                raw: vec![0x03, 0x0C, 0x00, 0x10],
            });
        assert!(matches!(
            default_valued_tail.to_data_block(),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 3,
                length: 4,
                minimum: 5
            })
        ));

        let wrong_oui = CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::DolbyVision {
            version: 2,
            raw: vec![0x03, 0x0C, 0x00, 2],
        });
        assert!(matches!(
            wrong_oui.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaVendorOui { .. })
        ));

        let invalid_rate = CtaDataBlockView::VendorSpecific(CtaVendorSpecificBlock::HdmiForum {
            version: 1,
            max_tmds_character_rate_mhz: Some(701),
            scdc_flags: 0,
            max_frl_rate: None,
            deep_color_420_flags: 0,
            vrr_flags: None,
            vrr_min_hz: None,
            vrr_max_hz: None,
            dsc_flags: None,
            dsc_max_slices: None,
            dsc_total_chunk_kbytes: None,
            raw: vec![0xD8, 0x5D, 0xC4, 1, 0, 0, 0, 0],
        });
        assert!(matches!(
            invalid_rate.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaVendorRate {
                field: "max_tmds_character_rate_mhz",
                value: 701
            })
        ));
    }

    #[test]
    fn rejects_unrepresentable_cta_typed_view_fields() {
        assert!(matches!(
            (CtaDataBlockView::Video {
                modes: vec![CtaVideoMode {
                    vic: 128,
                    native: false
                }],
            })
            .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaVideoCode { index: 0, vic: 128 })
        ));
        assert!(matches!(
            (CtaDataBlockView::Audio {
                descriptors: vec![CtaAudioDescriptor {
                    format: 32,
                    channels: 2,
                    sample_rates: 0,
                    format_specific: 0,
                }],
            })
            .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaAudioFormat {
                index: 0,
                format: 32
            })
        ));
        assert!(matches!(
            (CtaDataBlockView::Audio {
                descriptors: vec![CtaAudioDescriptor {
                    format: 1,
                    channels: 0,
                    sample_rates: 0,
                    format_specific: 0,
                }],
            })
            .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaAudioChannels {
                index: 0,
                channels: 0
            })
        ));
    }
    #[test]
    fn rejects_empty_and_malformed_cta_typed_payloads() {
        assert!(matches!(
            (CtaDataBlockView::Video { modes: vec![] }).to_data_block(),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 2,
                length: 0,
                minimum: 1
            })
        ));
        assert!(matches!(
            (CtaDataBlockView::Audio {
                descriptors: vec![]
            })
            .to_data_block(),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 1,
                length: 0,
                minimum: 3
            })
        ));
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::AdaptiveSync(CtaAdaptiveSync {
                flags: 0,
                min_refresh_hz: 48,
                max_refresh_hz: 144,
                raw: vec![],
            }))
            .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                expected_tag: 0x1A,
                actual_tag: None,
                length: 0
            })
        ));
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::AdaptiveSync(CtaAdaptiveSync {
                flags: 0,
                min_refresh_hz: 48,
                max_refresh_hz: 144,
                raw: vec![0x05, 0x01],
            }))
            .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                expected_tag: 0x1A,
                actual_tag: Some(0x05),
                length: 2
            })
        ));
        assert!(matches!(
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdrStaticMetadata {
                eotf_flags: 0,
                metadata_descriptor_flags: 0,
                max_luminance: None,
                max_frame_average_luminance: Some(0x20),
                min_luminance: None,
                raw: vec![],
            })
            .to_data_block(),
            Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                expected_tag: 0x06,
                actual_tag: None,
                length: 0
            })
        ));
    }

    #[test]
    fn rejects_unrepresentable_raw_cta_data_block() {
        let invalid_tag = CtaDataBlock {
            tag: 8,
            payload: Vec::new(),
        };
        assert!(matches!(
            invalid_tag.encode(),
            Err(ExtensionWriteError::InvalidCtaTag { tag: 8 })
        ));

        let oversized = CtaDataBlock {
            tag: 2,
            payload: vec![0; 32],
        };
        assert!(matches!(
            oversized.encode(),
            Err(ExtensionWriteError::CtaPayloadTooLong {
                length: 32,
                maximum: 31
            })
        ));
    }

    #[test]
    fn rejects_displayid_detailed_timing_payload_over_121_bytes() {
        let timing = DisplayIdDetailedTiming {
            pixel_clock_khz: 60_000,
            h_active: 1920,
            h_blank: 280,
            h_sync_offset: 88,
            h_sync_width: 44,
            v_active: 1080,
            v_blank: 45,
            v_sync_offset: 5,
            v_sync_width: 6,
            h_sync_positive: true,
            v_sync_positive: true,
            aspect_ratio: DisplayIdAspectRatio::OneToOne,
            interlaced: false,
            stereo_3d: DisplayIdStereo3d::Mono,
            preferred: false,
            ycbcr420: false,
        };
        let view = DisplayIdDataBlockView::DetailedTiming {
            timings: vec![timing; 7],
        };

        assert!(matches!(
            view.to_data_block_with_tag(0x03),
            Err(ExtensionWriteError::DisplayIdPayloadTooLong {
                length: 140,
                maximum: 121
            })
        ));
    }

    #[test]
    fn constructs_display_id_from_data_blocks() {
        let blocks = [DisplayIdDataBlock {
            tag: 0x55,
            revision: 1,
            payload: vec![0xAA, 0xBB],
        }];
        let block = EdidBlock::from_display_id_data_blocks(0x20, 2, 0, &blocks).unwrap();
        assert_eq!(block.raw[0], 0x70);
        assert_eq!(block.raw[1], 0x20);
        assert_eq!(block.display_id_data_blocks().unwrap(), blocks);
        assert_eq!(block.validate(), Ok(()));
    }

    #[test]
    fn rejects_display_id_payload_over_121_bytes() {
        let blocks = [DisplayIdDataBlock {
            tag: 1,
            revision: 0,
            payload: vec![0; 119],
        }];
        assert!(matches!(
            EdidBlock::from_display_id_data_blocks(0x20, 2, 0, &blocks),
            Err(ExtensionWriteError::DisplayIdPayloadTooLong {
                length: 122,
                maximum: 121
            })
        ));
    }

    #[test]
    fn replaces_display_id_data_blocks_and_preserves_header_fields() {
        let mut block = EdidBlock::from_display_id_data_blocks(
            0x20,
            2,
            3,
            &[DisplayIdDataBlock {
                tag: 0x55,
                revision: 1,
                payload: vec![0xAA],
            }],
        )
        .unwrap();
        block
            .replace_display_id_data_blocks(&[DisplayIdDataBlock {
                tag: 0x56,
                revision: 2,
                payload: vec![0xBB, 0xCC],
            }])
            .unwrap();
        assert_eq!(block.raw[1], 0x20);
        assert_eq!(block.raw[3], 2);
        assert_eq!(block.raw[4], 3);
        assert_eq!(block.display_id_data_blocks().unwrap()[0].tag, 0x56);
        assert_eq!(block.validate(), Ok(()));
    }

    #[test]
    fn display_id_string_blocks_roundtrip_and_are_accessible() {
        let serial_bytes = b"SN-42\n         ".to_vec();
        let text_bytes = b"APP TEXT\n".to_vec();
        let serial_block = DisplayIdDataBlock {
            tag: 0x0A,
            revision: 0,
            payload: serial_bytes.clone(),
        };
        let text_block = DisplayIdDataBlock {
            tag: 0x0B,
            revision: 0,
            payload: text_bytes.clone(),
        };
        let serial_view = serial_block.view().unwrap();
        let DisplayIdDataBlockView::ProductSerialNumber { serial } = &serial_view else {
            panic!("expected ProductSerialNumber view");
        };
        assert_eq!(serial.bytes, serial_bytes);
        assert_eq!(serial.as_str(), Some("SN-42\n         "));
        assert_eq!(serial_view.to_data_block().unwrap(), serial_block);
        assert!(matches!(
            serial_view.to_data_block_with_tag(0x0B),
            Err(ExtensionWriteError::InvalidDisplayIdTag { tag: 0x0B })
        ));

        let text_view = text_block.view().unwrap();
        let DisplayIdDataBlockView::GeneralPurposeAsciiString { text } = &text_view else {
            panic!("expected GeneralPurposeAsciiString view");
        };
        assert_eq!(text.bytes, text_bytes);
        assert_eq!(text.as_str(), Some("APP TEXT\n"));
        assert_eq!(text_view.to_data_block().unwrap(), text_block);
        assert!(matches!(
            text_view.to_data_block_with_tag(0x0A),
            Err(ExtensionWriteError::InvalidDisplayIdTag { tag: 0x0A })
        ));

        // Non-UTF-8 payloads stay lossless and use the lossy helper.
        let invalid = DisplayIdDataBlock {
            tag: 0x0A,
            revision: 0,
            payload: vec![0xFF, 0x0A],
        };
        let DisplayIdDataBlockView::ProductSerialNumber { serial } = invalid.view().unwrap() else {
            panic!("expected ProductSerialNumber view");
        };
        assert!(serial.as_str().is_none());
        assert!(serial.lossy().contains('\u{FFFD}'));

        let block = EdidBlock::from_display_id_data_blocks(0x13, 3, 0, &[serial_block, text_block])
            .unwrap();
        assert_eq!(
            block.display_id_product_serial_numbers().unwrap(),
            vec![DisplayIdStringBlock {
                bytes: b"SN-42\n         ".to_vec()
            }]
        );
        assert_eq!(
            block.display_id_general_purpose_strings().unwrap(),
            vec![DisplayIdStringBlock {
                bytes: b"APP TEXT\n".to_vec()
            }]
        );
    }

    #[test]
    fn display_id_stereo_interface_decodes_methods_and_timing_codes() {
        let field_sequential = DisplayIdDataBlock {
            tag: 0x10,
            revision: 0x01,
            payload: vec![0x02, 0x00, 0x01],
        };
        let view = field_sequential.view().unwrap();
        let DisplayIdDataBlockView::StereoInterface { interface } = &view else {
            panic!("expected StereoInterface view");
        };
        assert_eq!(
            interface,
            &DisplayIdStereoInterface {
                timing_scope: DisplayIdStereoTimingScope::Explicit3d,
                method: DisplayIdStereoMethod::FieldSequential {
                    lr_polarity_0_1: true,
                },
                timing_codes: vec![],
            }
        );
        assert_eq!(view.to_data_block_with_tag(0x10).unwrap(), field_sequential);
        assert_eq!(
            view.to_data_block().unwrap(),
            DisplayIdDataBlock {
                tag: 0x27,
                revision: 0x01,
                payload: vec![0x02, 0x00, 0x01],
            }
        );

        // Revision 0x41: explicit-3D scope plus listed timing codes.
        let with_codes = DisplayIdDataBlock {
            tag: 0x27,
            revision: 0x41,
            payload: vec![0x02, 0x03, 0x03, 0x42, 0x10, 0x61, 0x01, 0x1C],
        };
        let view = with_codes.view().unwrap();
        let DisplayIdDataBlockView::StereoInterface { interface } = &view else {
            panic!("expected StereoInterface view");
        };
        assert_eq!(
            interface.timing_scope,
            DisplayIdStereoTimingScope::Explicit3dWithListedCodes
        );
        assert_eq!(
            interface.method,
            DisplayIdStereoMethod::DualInterface {
                right_eye: true,
                mirroring: DisplayIdStereoMirroring::LeftRight,
            }
        );
        assert_eq!(
            interface.timing_codes,
            vec![
                DisplayIdStereoTimingCodeGroup {
                    code_type: 1,
                    codes: vec![0x10, 0x61],
                },
                DisplayIdStereoTimingCodeGroup {
                    code_type: 0,
                    codes: vec![0x1C],
                },
            ]
        );
        assert_eq!(view.to_data_block_with_tag(0x27).unwrap(), with_codes);
        assert_eq!(view.to_data_block_with_tag(0x10).unwrap().revision, 0x41);

        // Pixel-interleaved method with eight mask rows.
        let pixel = DisplayIdDataBlock {
            tag: 0x27,
            revision: 0x81, // All listed timings, revision 1.
            payload: vec![0x09, 0x02, 1, 2, 3, 4, 5, 6, 7, 8],
        };
        let view = pixel.view().unwrap();
        let DisplayIdDataBlockView::StereoInterface { interface } = &view else {
            panic!("expected StereoInterface view");
        };
        assert_eq!(
            interface.timing_scope,
            DisplayIdStereoTimingScope::AllListedTimings
        );
        assert_eq!(
            interface.method,
            DisplayIdStereoMethod::PixelInterleaved {
                pattern: [1, 2, 3, 4, 5, 6, 7, 8],
            }
        );
        assert_eq!(view.to_data_block_with_tag(0x27).unwrap(), pixel);

        // Remaining methods, including proprietary and reserved parameter bytes.
        let cases = [
            (
                vec![0x02, 0x01, 0x00],
                DisplayIdStereoMethod::SideBySide {
                    right_eye_in_left_half: false,
                },
            ),
            (
                vec![0x03, 0x04, 0x04, 0x07],
                DisplayIdStereoMethod::MultiView {
                    views: 0x04,
                    interleaving_method: 0x07,
                },
            ),
            (
                vec![0x02, 0x05, 0x01],
                DisplayIdStereoMethod::StackedFrame {
                    right_eye_in_top_half: true,
                },
            ),
            (
                vec![0x03, 0xFF, 0xAA, 0xBB],
                DisplayIdStereoMethod::Proprietary {
                    parameters: vec![0xAA, 0xBB],
                },
            ),
            (
                vec![0x02, 0x7E, 0x55],
                DisplayIdStereoMethod::Reserved {
                    code: 0x7E,
                    parameters: vec![0x55],
                },
            ),
        ];
        for (payload, method) in cases {
            let block = DisplayIdDataBlock {
                tag: 0x10,
                revision: 0x01,
                payload,
            };
            let view = block.view().unwrap();
            let DisplayIdDataBlockView::StereoInterface { interface } = &view else {
                panic!("expected StereoInterface view");
            };
            assert_eq!(interface.method, method);
            assert_eq!(view.to_data_block_with_tag(0x10).unwrap(), block);
        }

        let block = EdidBlock::from_display_id_data_blocks(
            0x20,
            2,
            0,
            &[
                field_sequential,
                DisplayIdDataBlock {
                    tag: 0x27,
                    revision: 0x01,
                    payload: vec![0x02, 0x01, 0x01],
                },
            ],
        )
        .unwrap();
        assert_eq!(block.display_id_stereo_interfaces().unwrap().len(), 2);
    }

    #[test]
    fn display_id_stereo_interface_rejects_malformed_and_unencodable_views() {
        let malformed = [
            (
                DisplayIdDataBlock {
                    tag: 0x10,
                    revision: 0x01,
                    payload: vec![],
                },
                "length",
            ),
            (
                DisplayIdDataBlock {
                    tag: 0x10,
                    revision: 0x01,
                    payload: vec![0x00],
                },
                "payload",
            ),
            (
                DisplayIdDataBlock {
                    tag: 0x10,
                    revision: 0x01,
                    payload: vec![0x03, 0x00, 0x01],
                },
                "payload",
            ),
            (
                DisplayIdDataBlock {
                    tag: 0x10,
                    revision: 0x01,
                    payload: vec![0x03, 0x02, 1, 2],
                },
                "parameter",
            ),
            (
                DisplayIdDataBlock {
                    tag: 0x10,
                    revision: 0x01,
                    payload: vec![0x02, 0x00, 0x01, 0x00],
                },
                "timing",
            ),
            (
                DisplayIdDataBlock {
                    tag: 0x10,
                    revision: 0x41,
                    payload: vec![0x02, 0x00, 0x01, 0x05, 0x10],
                },
                "timing",
            ),
        ];
        for (block, expected) in malformed {
            let error = block.view().unwrap_err();
            let message = error.to_string();
            assert!(
                message.contains(expected),
                "unexpected error for {block:?}: {message}"
            );
            assert!(matches!(
                error,
                ExtensionError::InvalidDisplayIdDataBlockLength { .. }
                    | ExtensionError::InvalidDisplayIdStereoInterface { .. }
            ));
        }

        let base = DisplayIdStereoInterface {
            timing_scope: DisplayIdStereoTimingScope::Explicit3dWithListedCodes,
            method: DisplayIdStereoMethod::FieldSequential {
                lr_polarity_0_1: false,
            },
            timing_codes: vec![DisplayIdStereoTimingCodeGroup {
                code_type: 4,
                codes: vec![],
            }],
        };
        let view = DisplayIdDataBlockView::StereoInterface { interface: base };
        assert!(matches!(
            view.to_data_block_with_tag(0x27),
            Err(ExtensionWriteError::InvalidDisplayIdStereoField {
                field: "code_type",
                value: 4,
                maximum: 3,
            })
        ));
        let view = DisplayIdDataBlockView::StereoInterface {
            interface: DisplayIdStereoInterface {
                timing_scope: DisplayIdStereoTimingScope::Explicit3dWithListedCodes,
                method: DisplayIdStereoMethod::FieldSequential {
                    lr_polarity_0_1: false,
                },
                timing_codes: vec![DisplayIdStereoTimingCodeGroup {
                    code_type: 0,
                    codes: vec![0; 32],
                }],
            },
        };
        assert!(matches!(
            view.to_data_block_with_tag(0x27),
            Err(ExtensionWriteError::InvalidDisplayIdStereoField {
                field: "timing_code_count",
                value: 32,
                maximum: 31,
            })
        ));
        let view = DisplayIdDataBlockView::StereoInterface {
            interface: DisplayIdStereoInterface {
                timing_scope: DisplayIdStereoTimingScope::Explicit3d,
                method: DisplayIdStereoMethod::FieldSequential {
                    lr_polarity_0_1: false,
                },
                timing_codes: vec![DisplayIdStereoTimingCodeGroup {
                    code_type: 1,
                    codes: vec![16],
                }],
            },
        };
        assert_eq!(
            view.to_data_block_with_tag(0x27),
            Err(ExtensionWriteError::InvalidDisplayIdStereoLayout {
                reason: "timing codes require a timing scope that lists them",
            })
        );
        let view = DisplayIdDataBlockView::StereoInterface {
            interface: DisplayIdStereoInterface {
                timing_scope: DisplayIdStereoTimingScope::Explicit3dWithListedCodes,
                method: DisplayIdStereoMethod::Reserved {
                    code: 1,
                    parameters: vec![],
                },
                timing_codes: vec![],
            },
        };
        assert_eq!(
            view.to_data_block_with_tag(0x27),
            Err(ExtensionWriteError::InvalidDisplayIdStereoLayout {
                reason: "reserved stereo method uses a defined method code",
            })
        );
        assert_eq!(
            view.to_data_block_with_tag(0x0B),
            Err(ExtensionWriteError::InvalidDisplayIdTag { tag: 0x0B })
        );
    }

    #[test]
    fn cta_native_video_resolution_decodes_and_roundtrips() {
        let block = CtaDataBlock {
            tag: 7,
            payload: vec![0x08, 0x81, 0x81, 0xBC, 0x02, 0x38, 0x04],
        };
        let view = block.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::NativeVideoResolution(res)) =
            &view
        else {
            panic!("expected NativeVideoResolution view");
        };
        assert_eq!(res.short_video_reference, 0x81);
        assert_eq!(res.reference(), CtaVideoFormatPreferenceReference::Dtd(1));
        assert_eq!(res.flags, 0x81);
        assert!(res.has_image_size());
        assert!(res.image_size_uses_millimeters());
        assert_eq!(
            res.image_size,
            Some(CtaNativeVideoResolutionImageSize {
                width: 700,
                height: 1080,
            })
        );
        assert_eq!(res.image_size_tenth_millimeters(), Some((7000, 10800)));
        assert_eq!(res.raw, block.payload);
        assert_eq!(view.to_data_block().unwrap(), block);

        let tenth_mm = CtaDataBlock {
            tag: 7,
            payload: vec![0x08, 0x10, 0x01, 0x10, 0x01, 0x20, 0x01],
        };
        let view = tenth_mm.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::NativeVideoResolution(res)) =
            &view
        else {
            panic!("expected NativeVideoResolution view");
        };
        assert!(!res.image_size_uses_millimeters());
        assert_eq!(res.image_size_tenth_millimeters(), Some((0x0110, 0x0120)));
        assert_eq!(view.to_data_block().unwrap(), tenth_mm);

        let no_image = CtaDataBlock {
            tag: 7,
            payload: vec![0x08, 0x10],
        };
        let view = no_image.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::NativeVideoResolution(res)) =
            &view
        else {
            panic!("expected NativeVideoResolution view");
        };
        assert_eq!(res.flags, 0);
        assert_eq!(res.image_size, None);
        assert_eq!(view.to_data_block().unwrap(), no_image);

        assert_eq!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x08, 0x10, 0x01, 0x00],
            }
            .view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x08,
                length: 4,
                minimum: 7,
            })
        );
        assert_eq!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x08],
            }
            .view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x08,
                length: 1,
                minimum: 2,
            })
        );

        let bad_flag_view = CtaDataBlockView::Extended(
            CtaExtendedDataBlockView::NativeVideoResolution(CtaNativeVideoResolution {
                short_video_reference: 0x10,
                flags: 0x01,
                image_size: None,
                raw: vec![0x08, 0x10, 0x01, 0, 0, 0, 0],
            }),
        );
        assert!(matches!(
            bad_flag_view.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaNativeVideoResolutionLayout { .. })
        ));
        let unexpected_size = CtaDataBlockView::Extended(
            CtaExtendedDataBlockView::NativeVideoResolution(CtaNativeVideoResolution {
                short_video_reference: 0x10,
                flags: 0,
                image_size: Some(CtaNativeVideoResolutionImageSize {
                    width: 1,
                    height: 1,
                }),
                raw: vec![0x08, 0x10],
            }),
        );
        assert!(matches!(
            unexpected_size.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaNativeVideoResolutionLayout { .. })
        ));
        let short_tail = CtaDataBlockView::Extended(
            CtaExtendedDataBlockView::NativeVideoResolution(CtaNativeVideoResolution {
                short_video_reference: 0x10,
                flags: 0x81,
                image_size: Some(CtaNativeVideoResolutionImageSize {
                    width: 700,
                    height: 1080,
                }),
                raw: vec![0x08, 0x10, 0x81, 0, 0],
            }),
        );
        assert_eq!(
            short_tail.to_data_block(),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: 5,
                minimum: 7,
            })
        );
        let wrong_tag = CtaDataBlockView::Extended(
            CtaExtendedDataBlockView::NativeVideoResolution(CtaNativeVideoResolution {
                short_video_reference: 0x10,
                flags: 0,
                image_size: None,
                raw: vec![0x09, 0x10],
            }),
        );
        assert_eq!(
            wrong_tag.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaExtendedPayload {
                expected_tag: 0x08,
                actual_tag: Some(0x09),
                length: 2,
            })
        );

        let extension = EdidBlock::from_cta_data_blocks(3, &[block]).unwrap();
        assert_eq!(extension.cta_native_video_resolutions().unwrap().len(), 1);
    }

    #[test]
    fn cta_vtdb_type8_decodes_and_roundtrips() {
        let one_byte = CtaDataBlock {
            tag: 7,
            payload: vec![0x23, 0x21, 0x1C, 0x45],
        };
        let view = one_byte.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType8(vtdb)) = &view else {
            panic!("expected VtdbType8 view");
        };
        assert_eq!(
            vtdb,
            &CtaVtdbType8 {
                code_type: 0,
                code_size: 1,
                ycbcr420: true,
                codes: vec![0x1C, 0x45],
            }
        );
        assert_eq!(view.to_data_block().unwrap(), one_byte);

        let two_byte = CtaDataBlock {
            tag: 7,
            payload: vec![0x23, 0x69, 0x10, 0x00, 0x61, 0x00],
        };
        let view = two_byte.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType8(vtdb)) = &view else {
            panic!("expected VtdbType8 view");
        };
        assert_eq!(
            vtdb,
            &CtaVtdbType8 {
                code_type: 1,
                code_size: 2,
                ycbcr420: true,
                codes: vec![16, 97],
            }
        );
        assert_eq!(view.to_data_block().unwrap(), two_byte);

        assert_eq!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x23, 0x01],
            }
            .view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x23,
                length: 2,
                minimum: 3,
            })
        );
        assert_eq!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x23, 0x09, 0xAA],
            }
            .view(),
            Err(ExtensionError::InvalidCtaVtdbLength {
                extended_tag: 0x23,
                length: 3,
                reason: "Type VIII timing-code bytes do not match the declared code width",
            })
        );

        let bad_type =
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType8(CtaVtdbType8 {
                code_type: 4,
                code_size: 1,
                ycbcr420: false,
                codes: vec![1],
            }));
        assert_eq!(
            bad_type.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "code_type",
                value: 4,
                maximum: 3,
            })
        );
        let bad_size =
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType8(CtaVtdbType8 {
                code_type: 0,
                code_size: 3,
                ycbcr420: false,
                codes: vec![1],
            }));
        assert!(matches!(
            bad_size.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaVtdbLength {
                extended_tag: 0x23,
                ..
            })
        ));
        let empty = CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType8(CtaVtdbType8 {
            code_type: 0,
            code_size: 1,
            ycbcr420: false,
            codes: vec![],
        }));
        assert!(matches!(
            empty.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaVtdbLength {
                extended_tag: 0x23,
                ..
            })
        ));
        let oversized_code =
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType8(CtaVtdbType8 {
                code_type: 0,
                code_size: 1,
                ycbcr420: false,
                codes: vec![300],
            }));
        assert!(matches!(
            oversized_code.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaVtdbLength {
                extended_tag: 0x23,
                ..
            })
        ));
        let too_long =
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VtdbType8(CtaVtdbType8 {
                code_type: 0,
                code_size: 2,
                ycbcr420: false,
                codes: vec![0; 15],
            }));
        assert_eq!(
            too_long.to_data_block(),
            Err(ExtensionWriteError::CtaPayloadTooLong {
                length: 32,
                maximum: 31,
            })
        );

        let extension = EdidBlock::from_cta_data_blocks(3, &[one_byte, two_byte]).unwrap();
        assert_eq!(extension.cta_vtdb_type8_blocks().unwrap().len(), 2);
    }

    #[test]
    fn cta_hdmi_forum_sbtm_decodes_all_layouts_and_roundtrips() {
        let non_drdm = CtaDataBlock {
            tag: 7,
            payload: vec![0x7A, 0x21],
        };
        let view = non_drdm.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSbtm(sbtm)) = &view
        else {
            panic!("expected HdmiForumSbtm view");
        };
        assert_eq!(
            sbtm,
            &CtaHdmiForumSbtm {
                version: 1,
                grdm_support: CtaSbtmGrdmSupport::SdrRange,
                drdm: None,
            }
        );
        assert_eq!(view.to_data_block().unwrap(), non_drdm);

        let mut payload = vec![0x7A, 0xC2, 0x20];
        for (x, y) in [
            (32000u16, 28900u16),
            (30000, 60000),
            (15000, 6000),
            (31270, 32900),
        ] {
            payload.extend_from_slice(&x.to_le_bytes());
            payload.extend_from_slice(&y.to_le_bytes());
        }
        payload.extend_from_slice(&[5, 200, 0x40, 100, 0x04, 101]);
        let explicit = CtaDataBlock { tag: 7, payload };
        let view = explicit.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSbtm(sbtm)) = &view
        else {
            panic!("expected HdmiForumSbtm view");
        };
        assert_eq!(sbtm.version, 2);
        assert_eq!(sbtm.grdm_support, CtaSbtmGrdmSupport::HdrRange);
        let drdm = sbtm.drdm.as_ref().unwrap();
        assert!(!drdm.use_hgig_drdm);
        assert_eq!(drdm.hgig_drdm, CtaSbtmHgigDrdm::NotUsed);
        assert!(drdm.max_rgb);
        assert_eq!(drdm.gamut, CtaSbtmGamut::Explicit);
        let chromaticities = drdm.chromaticities.unwrap();
        assert_eq!(
            chromaticities.red,
            CtaSbtmChromaticityPoint {
                x_raw: 32000,
                y_raw: 28900,
            }
        );
        assert!((chromaticities.red.x() - 0.64).abs() < 0.0001);
        assert!((chromaticities.red.y() - 0.578).abs() < 0.0001);
        let brightness = drdm.brightness.as_ref().unwrap();
        assert_eq!(brightness.min_brightness_10_raw, 5);
        assert_eq!(brightness.peak_brightness_100_raw, 200);
        assert_eq!(brightness.tone_mapping_points.len(), 2);
        assert_eq!(
            brightness.tone_mapping_points[0],
            CtaSbtmTonePoint {
                percentage_raw: 0x40,
                peak_brightness_raw: 100,
            }
        );
        assert!((brightness.tone_mapping_points[0].percentage() - 25.0).abs() < 1e-4);
        assert!(brightness.min_brightness_10_nits() >= 0.0);
        assert!(brightness.peak_brightness_100_nits() > brightness.min_brightness_10_nits());
        assert_eq!(view.to_data_block().unwrap(), explicit);

        let hgig = CtaDataBlock {
            tag: 7,
            payload: vec![0x7A, 0xC1, 0x51],
        };
        let view = hgig.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSbtm(sbtm)) = &view
        else {
            panic!("expected HdmiForumSbtm view");
        };
        let drdm = sbtm.drdm.as_ref().unwrap();
        assert!(drdm.use_hgig_drdm);
        assert_eq!(drdm.hgig_drdm, CtaSbtmHgigDrdm::Pbnits600);
        assert!(!drdm.max_rgb);
        assert_eq!(drdm.gamut, CtaSbtmGamut::Bt709);
        assert_eq!(drdm.chromaticities, None);
        assert_eq!(drdm.brightness, None);
        assert_eq!(view.to_data_block().unwrap(), hgig);

        let malformed = [
            (
                vec![0x7A],
                ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag: 0x7A,
                    length: 1,
                    minimum: 2,
                },
            ),
            (
                vec![0x7A, 0x80],
                ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag: 0x7A,
                    length: 2,
                    minimum: 3,
                },
            ),
            (
                vec![0x7A, 0x01, 0x00],
                ExtensionError::InvalidCtaSbtmLayout {
                    reason: "trailing bytes without a D-RDM section",
                },
            ),
            (
                vec![0x7A, 0x80, 0x00, 1, 2],
                ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag: 0x7A,
                    length: 5,
                    minimum: 19,
                },
            ),
            (
                vec![0x7A, 0x80, 0x40],
                ExtensionError::TruncatedExtendedDataBlock {
                    extended_tag: 0x7A,
                    length: 3,
                    minimum: 5,
                },
            ),
            (
                vec![0x7A, 0x80, 0x40, 1, 2, 3],
                ExtensionError::InvalidCtaSbtmLayout {
                    reason: "incomplete tone-mapping point",
                },
            ),
            (
                vec![0x7A, 0x80, 0x40, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2],
                ExtensionError::InvalidCtaSbtmLayout {
                    reason: "more than four tone-mapping points",
                },
            ),
            (
                vec![0x7A, 0x80, 0x51, 1],
                ExtensionError::InvalidCtaSbtmLayout {
                    reason: "trailing bytes after an active HGIG D-RDM selection",
                },
            ),
        ];
        for (payload, expected) in malformed {
            assert_eq!(CtaDataBlock { tag: 7, payload }.view(), Err(expected));
        }

        let base_drdm = CtaSbtmDrdm {
            use_hgig_drdm: false,
            hgig_drdm: CtaSbtmHgigDrdm::NotUsed,
            max_rgb: false,
            gamut: CtaSbtmGamut::Bt709,
            chromaticities: None,
            brightness: Some(CtaSbtmBrightness {
                min_brightness_10_raw: 0,
                peak_brightness_100_raw: 0,
                tone_mapping_points: vec![],
            }),
        };
        let encode = |version: u8, drdm: Option<CtaSbtmDrdm>| {
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::HdmiForumSbtm(CtaHdmiForumSbtm {
                version,
                grdm_support: CtaSbtmGrdmSupport::NotSupported,
                drdm,
            }))
            .to_data_block()
        };
        assert_eq!(
            encode(0x10, None),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "version",
                value: 0x10,
                maximum: 0x0F,
            })
        );
        let mut explicit_missing = base_drdm.clone();
        explicit_missing.gamut = CtaSbtmGamut::Explicit;
        assert!(matches!(
            encode(0, Some(explicit_missing)),
            Err(ExtensionWriteError::InvalidCtaSbtmLayout { .. })
        ));
        let mut non_explicit_with_chroma = base_drdm.clone();
        non_explicit_with_chroma.chromaticities = Some(CtaSbtmChromaticities {
            red: CtaSbtmChromaticityPoint { x_raw: 0, y_raw: 0 },
            green: CtaSbtmChromaticityPoint { x_raw: 0, y_raw: 0 },
            blue: CtaSbtmChromaticityPoint { x_raw: 0, y_raw: 0 },
            white: CtaSbtmChromaticityPoint { x_raw: 0, y_raw: 0 },
        });
        assert!(matches!(
            encode(0, Some(non_explicit_with_chroma)),
            Err(ExtensionWriteError::InvalidCtaSbtmLayout { .. })
        ));
        let mut hgig_with_brightness = base_drdm.clone();
        hgig_with_brightness.hgig_drdm = CtaSbtmHgigDrdm::Pbnits1000;
        assert!(matches!(
            encode(0, Some(hgig_with_brightness)),
            Err(ExtensionWriteError::InvalidCtaSbtmLayout { .. })
        ));
        let mut invalid_reserved_hgig = base_drdm.clone();
        invalid_reserved_hgig.hgig_drdm = CtaSbtmHgigDrdm::Reserved(8);
        invalid_reserved_hgig.brightness = None;
        assert_eq!(
            encode(0, Some(invalid_reserved_hgig)),
            Err(ExtensionWriteError::InvalidCtaSbtmLayout {
                reason: "reserved HGIG D-RDM code must be in 5..=7",
            })
        );
        let mut valid_reserved_hgig = base_drdm.clone();
        valid_reserved_hgig.hgig_drdm = CtaSbtmHgigDrdm::Reserved(5);
        valid_reserved_hgig.brightness = None;
        assert_eq!(
            encode(0, Some(valid_reserved_hgig)).unwrap().payload,
            vec![0x7A, 0x80, 0x45]
        );
        let mut missing_brightness = base_drdm.clone();
        missing_brightness.brightness = None;
        assert!(matches!(
            encode(0, Some(missing_brightness)),
            Err(ExtensionWriteError::InvalidCtaSbtmLayout { .. })
        ));
        let mut too_many_points = base_drdm;
        too_many_points
            .brightness
            .as_mut()
            .unwrap()
            .tone_mapping_points = vec![
            CtaSbtmTonePoint {
                percentage_raw: 0,
                peak_brightness_raw: 0,
            };
            5
        ];
        assert!(matches!(
            encode(0, Some(too_many_points)),
            Err(ExtensionWriteError::InvalidCtaSbtmLayout { .. })
        ));

        let extension = EdidBlock::from_cta_data_blocks(3, &[non_drdm, explicit, hgig]).unwrap();
        assert_eq!(extension.cta_hdmi_forum_sbtm_blocks().unwrap().len(), 3);
    }

    #[test]
    fn cta_room_configuration_decodes_and_roundtrips() {
        let minimal = CtaDataBlock {
            tag: 7,
            payload: vec![0x13, 0x00, 0x03, 0x00, 0x00],
        };
        let view = minimal.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::RoomConfiguration(room)) = &view
        else {
            panic!("expected RoomConfiguration view");
        };
        assert_eq!(room.flags, 0);
        assert!(room.speaker_presence_mask.front_left_right());
        assert!(room.speaker_presence_mask.lfe());
        assert_eq!(room.max_x_dm, None);
        assert_eq!(room.max_y_dm, None);
        assert_eq!(room.max_z_dm, None);
        assert_eq!(room.display_x, None);
        assert_eq!(room.display_y, None);
        assert_eq!(room.display_z, None);
        assert!(!room.has_display_flag());
        assert!(!room.has_speaker_location_block());
        assert_eq!(room.speaker_count(), None);
        assert_eq!(room.display_position(), None);
        assert_eq!(view.to_data_block().unwrap(), minimal);

        let full = CtaDataBlock {
            tag: 7,
            payload: vec![0x13, 0xE5, 0x0B, 0x01, 0x00, 30, 20, 10, 0xE0, 64, 0],
        };
        let view = full.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::RoomConfiguration(room)) = &view
        else {
            panic!("expected RoomConfiguration view");
        };
        assert_eq!(room.flags, 0xE5);
        assert_eq!(room.speaker_presence_mask.raw_mask, [0x0B, 0x01, 0x00]);
        assert!(room.has_display_flag());
        assert!(room.has_speaker_location_block());
        assert_eq!(room.speaker_count(), Some(6));
        assert_eq!(room.max_x_dm, Some(30));
        assert_eq!(room.max_y_dm, Some(20));
        assert_eq!(room.max_z_dm, Some(10));
        assert_eq!(room.display_x, Some(-32));
        assert_eq!(room.display_y, Some(64));
        assert_eq!(room.display_z, Some(0));
        assert_eq!(room.display_position(), Some([-0.5, 1.0, 0.0]));
        assert_eq!(view.to_data_block().unwrap(), full);

        let max_only = CtaDataBlock {
            tag: 7,
            payload: vec![0x13, 0x00, 0x00, 0x00, 0x00, 10, 20, 30],
        };
        let view = max_only.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::RoomConfiguration(room)) = &view
        else {
            panic!("expected RoomConfiguration view");
        };
        assert_eq!(room.max_x_dm, Some(10));
        assert_eq!(room.display_x, None);
        assert_eq!(view.to_data_block().unwrap(), max_only);

        assert_eq!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x13, 0x00, 0x00, 0x00],
            }
            .view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x13,
                length: 4,
                minimum: 5,
            })
        );

        let room = CtaRoomConfiguration {
            flags: 0xC4,
            speaker_presence_mask: CtaSpeakerAllocation {
                raw_mask: [0x07, 0x00, 0x00],
            },
            max_x_dm: Some(45),
            max_y_dm: Some(35),
            max_z_dm: Some(25),
            display_x: Some(-16),
            display_y: Some(32),
            display_z: Some(48),
            raw: vec![0x13, 0x00, 0x00, 0x00, 0x00, 0, 0, 0, 0, 0, 0],
        };
        let encoded = CtaDataBlockView::Extended(CtaExtendedDataBlockView::RoomConfiguration(room))
            .to_data_block()
            .unwrap();
        assert_eq!(
            encoded.payload,
            vec![0x13, 0xC4, 0x07, 0x00, 0x00, 45, 35, 25, 0xF0, 32, 48]
        );

        let partial_max = CtaDataBlockView::Extended(CtaExtendedDataBlockView::RoomConfiguration(
            CtaRoomConfiguration {
                flags: 0,
                speaker_presence_mask: CtaSpeakerAllocation { raw_mask: [0; 3] },
                max_x_dm: Some(1),
                max_y_dm: None,
                max_z_dm: None,
                display_x: None,
                display_y: None,
                display_z: None,
                raw: vec![0x13, 0, 0, 0, 0, 0, 0, 0],
            },
        ));
        assert!(matches!(
            partial_max.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaRoomConfigurationLayout { .. })
        ));
        let display_without_max = CtaDataBlockView::Extended(
            CtaExtendedDataBlockView::RoomConfiguration(CtaRoomConfiguration {
                flags: 0x80,
                speaker_presence_mask: CtaSpeakerAllocation { raw_mask: [0; 3] },
                max_x_dm: None,
                max_y_dm: None,
                max_z_dm: None,
                display_x: Some(1),
                display_y: Some(2),
                display_z: Some(3),
                raw: vec![0x13, 0, 0, 0, 0],
            }),
        );
        assert!(matches!(
            display_without_max.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaRoomConfigurationLayout { .. })
        ));
        let raw_with_unrepresented_max = CtaDataBlockView::Extended(
            CtaExtendedDataBlockView::RoomConfiguration(CtaRoomConfiguration {
                flags: 0,
                speaker_presence_mask: CtaSpeakerAllocation { raw_mask: [0; 3] },
                max_x_dm: None,
                max_y_dm: None,
                max_z_dm: None,
                display_x: None,
                display_y: None,
                display_z: None,
                raw: vec![0x13, 0, 0, 0, 0, 0, 0, 0],
            }),
        );
        assert!(matches!(
            raw_with_unrepresented_max.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaRoomConfigurationLayout { .. })
        ));

        let extension = EdidBlock::from_cta_data_blocks(3, &[minimal, full]).unwrap();
        assert_eq!(extension.cta_room_configurations().unwrap().len(), 2);
    }

    #[test]
    fn cta_speaker_location_decodes_and_roundtrips() {
        let block = CtaDataBlock {
            tag: 7,
            payload: vec![0x14, 0x21, 0x00, 0x62, 0x03, 40, 64, 0],
        };
        let view = block.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::SpeakerLocation(locations)) =
            &view
        else {
            panic!("expected SpeakerLocation view");
        };
        assert_eq!(
            locations.entries,
            vec![
                CtaSpeakerLocation {
                    flags: 0x21,
                    location: 0x00,
                    coordinates: None,
                },
                CtaSpeakerLocation {
                    flags: 0x62,
                    location: 0x03,
                    coordinates: Some(CtaSpeakerCoordinates { x: 40, y: 64, z: 0 }),
                },
            ]
        );
        assert_eq!(locations.entries[0].channel_index(), 1);
        assert!(locations.entries[0].is_active());
        assert!(!locations.entries[0].coordinates_present());
        assert_eq!(locations.entries[0].location_code(), 0);
        assert_eq!(locations.entries[1].channel_index(), 2);
        assert_eq!(locations.entries[1].location_code(), 3);
        assert_eq!(
            locations.entries[1].coordinates.unwrap().position(),
            [0.625, 1.0, 0.0]
        );
        assert_eq!(view.to_data_block().unwrap(), block);

        // Coordinate flag without a full coordinate triple keeps a 2-byte entry.
        let short_coord = CtaDataBlock {
            tag: 7,
            payload: vec![0x14, 0x40, 0x05],
        };
        let view = short_coord.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::SpeakerLocation(locations)) =
            &view
        else {
            panic!("expected SpeakerLocation view");
        };
        assert_eq!(
            locations.entries,
            vec![CtaSpeakerLocation {
                flags: 0x40,
                location: 0x05,
                coordinates: None,
            }]
        );
        assert_eq!(view.to_data_block().unwrap(), short_coord);

        assert_eq!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x14, 0x00],
            }
            .view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x14,
                length: 2,
                minimum: 3,
            })
        );
        assert_eq!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x14, 0x00, 0x00, 0x55],
            }
            .view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x14,
                length: 4,
                minimum: 5,
            })
        );

        let empty = CtaDataBlockView::Extended(CtaExtendedDataBlockView::SpeakerLocation(
            CtaSpeakerLocationDataBlock { entries: vec![] },
        ));
        assert_eq!(
            empty.to_data_block(),
            Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: 1,
                minimum: 3,
            })
        );
        let missing_flag = CtaDataBlockView::Extended(CtaExtendedDataBlockView::SpeakerLocation(
            CtaSpeakerLocationDataBlock {
                entries: vec![CtaSpeakerLocation {
                    flags: 0x20,
                    location: 0x00,
                    coordinates: Some(CtaSpeakerCoordinates { x: 1, y: 2, z: 3 }),
                }],
            },
        ));
        assert_eq!(
            missing_flag.to_data_block(),
            Err(ExtensionWriteError::InvalidCtaSpeakerLocationLayout {
                reason: "coordinates require the coordinate-present flag",
            })
        );
        let too_long = CtaDataBlockView::Extended(CtaExtendedDataBlockView::SpeakerLocation(
            CtaSpeakerLocationDataBlock {
                entries: vec![
                    CtaSpeakerLocation {
                        flags: 0x60,
                        location: 0x00,
                        coordinates: Some(CtaSpeakerCoordinates { x: 1, y: 2, z: 3 }),
                    };
                    7
                ],
            },
        ));
        assert_eq!(
            too_long.to_data_block(),
            Err(ExtensionWriteError::CtaPayloadTooLong {
                length: 36,
                maximum: 31,
            })
        );

        let extension = EdidBlock::from_cta_data_blocks(3, &[block]).unwrap();
        assert_eq!(extension.cta_speaker_location_blocks().unwrap().len(), 1);
    }

    #[test]
    fn cta_vesa_display_device_decodes_and_roundtrips() {
        let mut payload = vec![0x02];
        payload.extend_from_slice(&[
            0x94, 0x14, 0x01, 0x66, 0x58, 0x00, 0x0A, 0xA0, 0x05, 0x3C, 0x5A, 0x07, 0x1B, 0x1B,
            0xE8, 0xC0, 0x83, 0xC5, 0x3C, 0x97, 0x69, 0x02, 0x96, 0x64, 0x4B, 0x32, 0x00, 0x00,
            0x8C, 0x53,
        ]);
        assert_eq!(payload.len(), 31);
        let block = CtaDataBlock { tag: 7, payload };
        let view = block.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VesaDisplayDevice(device)) = &view
        else {
            panic!("expected VesaDisplayDevice view");
        };
        assert_eq!(
            device.interface,
            CtaVesaDisplayInterface::DisplayPort { channels: 4 }
        );
        assert_eq!(device.interface_version_major, 1);
        assert_eq!(device.interface_version_minor, 4);
        assert_eq!(device.content_protection, CtaVesaContentProtection::Hdcp);
        assert_eq!(device.min_clock_mhz, 25);
        assert_eq!(device.max_clock_mhz, 600);
        assert_eq!(device.native_width, 2560);
        assert_eq!(device.native_height, 1440);
        assert_eq!(device.aspect_ratio_raw, 60);
        assert!((device.aspect_ratio() - 1.6).abs() < 1e-5);
        assert_eq!(
            device.default_orientation,
            CtaVesaDefaultOrientation::Portrait
        );
        assert_eq!(
            device.rotation_capability,
            CtaVesaRotationCapability::Clockwise90
        );
        assert_eq!(
            device.zero_pixel_location,
            CtaVesaZeroPixelLocation::LowerLeft
        );
        assert_eq!(device.scan_direction, CtaVesaScanDirection::MinorAxisFast);
        assert_eq!(device.subpixel_layout, CtaVesaSubpixelLayout::DeltaRgbTriad);
        assert_eq!(device.horizontal_pitch_hundredths_mm, 27);
        assert_eq!(device.vertical_pitch_hundredths_mm, 27);
        assert_eq!(device.dithering, CtaVesaDithering::SpatialAndTemporal);
        assert!(device.direct_drive);
        assert!(!device.overdrive_not_recommended);
        assert!(device.deinterlacing);
        assert!(device.audio_support);
        assert!(device.separate_audio_inputs);
        assert!(!device.audio_input_override);
        assert_eq!(device.audio_delay_raw, 0x83);
        assert_eq!(device.audio_delay_ms(), Some(6));
        assert_eq!(
            device.frame_rate_conversion,
            CtaVesaFrameRateConversion::Advanced
        );
        assert_eq!(device.frame_rate_deviation_fps, 5);
        assert_eq!(device.nominal_frame_rate_fps, 60);
        assert_eq!(device.interface_color_depth_bpc, 10);
        assert_eq!(device.display_color_depth_bpc, 8);
        assert_eq!(
            device.additional_primaries,
            vec![
                CtaVesaChromaticity {
                    x_raw: 601,
                    y_raw: 402,
                },
                CtaVesaChromaticity {
                    x_raw: 302,
                    y_raw: 201,
                },
            ]
        );
        assert!((device.additional_primaries[0].x() - 601.0 / 1024.0).abs() < 1e-6);
        assert!((device.additional_primaries[1].y() - 201.0 / 1024.0).abs() < 1e-6);
        assert_eq!(device.response_time_ms, 12);
        assert!(device.response_time_white_to_black);
        assert_eq!(device.horizontal_overscan_percent, 5);
        assert_eq!(device.vertical_overscan_percent, 3);
        assert_eq!(view.to_data_block().unwrap(), block);

        let mut analog_payload = block.payload.clone();
        analog_payload[1] = 0x02; // Analog NAVI-D.
        let analog = CtaDataBlock {
            tag: 7,
            payload: analog_payload,
        };
        let analog_view = analog.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VesaDisplayDevice(device)) =
            &analog_view
        else {
            panic!("expected VesaDisplayDevice view");
        };
        assert_eq!(
            device.interface,
            CtaVesaDisplayInterface::Analog(CtaVesaAnalogInterface::NaviD)
        );
        assert_eq!(analog_view.to_data_block().unwrap(), analog);

        let mut reserved_payload = block.payload.clone();
        reserved_payload[1] = 0xD5;
        let reserved = CtaDataBlock {
            tag: 7,
            payload: reserved_payload,
        };
        let reserved_view = reserved.view().unwrap();
        let CtaDataBlockView::Extended(CtaExtendedDataBlockView::VesaDisplayDevice(device)) =
            &reserved_view
        else {
            panic!("expected VesaDisplayDevice view");
        };
        assert_eq!(
            device.interface,
            CtaVesaDisplayInterface::Reserved {
                code: 13,
                detail: 5,
            }
        );
        assert_eq!(reserved_view.to_data_block().unwrap(), reserved);

        let audio_delay_none = CtaVesaDisplayDevice {
            audio_delay_raw: 0,
            ..device.clone()
        };
        assert_eq!(audio_delay_none.audio_delay_ms(), None);
        let audio_delay_negative = CtaVesaDisplayDevice {
            audio_delay_raw: 0x03,
            ..device.clone()
        };
        assert_eq!(audio_delay_negative.audio_delay_ms(), Some(-6));

        assert_eq!(
            CtaDataBlock {
                tag: 7,
                payload: vec![0x02; 30],
            }
            .view(),
            Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0x02,
                length: 30,
                minimum: 31,
            })
        );

        let base = CtaVesaDisplayDevice {
            interface: CtaVesaDisplayInterface::HdmiA,
            interface_version_major: 1,
            interface_version_minor: 4,
            content_protection: CtaVesaContentProtection::None,
            min_clock_mhz: 25,
            max_clock_mhz: 600,
            native_width: 1920,
            native_height: 1080,
            aspect_ratio_raw: 77,
            default_orientation: CtaVesaDefaultOrientation::Landscape,
            rotation_capability: CtaVesaRotationCapability::None,
            zero_pixel_location: CtaVesaZeroPixelLocation::UpperLeft,
            scan_direction: CtaVesaScanDirection::NotDefined,
            subpixel_layout: CtaVesaSubpixelLayout::RgbVerticalStripes,
            horizontal_pitch_hundredths_mm: 25,
            vertical_pitch_hundredths_mm: 25,
            dithering: CtaVesaDithering::None,
            direct_drive: false,
            overdrive_not_recommended: false,
            deinterlacing: false,
            audio_support: true,
            separate_audio_inputs: false,
            audio_input_override: false,
            audio_delay_raw: 0,
            frame_rate_conversion: CtaVesaFrameRateConversion::None,
            frame_rate_deviation_fps: 0,
            nominal_frame_rate_fps: 60,
            interface_color_depth_bpc: 8,
            display_color_depth_bpc: 8,
            additional_primaries: vec![],
            response_time_ms: 5,
            response_time_white_to_black: false,
            horizontal_overscan_percent: 0,
            vertical_overscan_percent: 0,
        };
        let encode = |device: &CtaVesaDisplayDevice| {
            CtaDataBlockView::Extended(CtaExtendedDataBlockView::VesaDisplayDevice(device.clone()))
                .to_data_block()
        };
        assert_eq!(
            encode(&CtaVesaDisplayDevice {
                interface_version_major: 16,
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "interface_version_major",
                value: 16,
                maximum: 15,
            })
        );
        assert_eq!(
            encode(&CtaVesaDisplayDevice {
                interface: CtaVesaDisplayInterface::Lvds { lanes: 16 },
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "interface_lanes",
                value: 16,
                maximum: 15,
            })
        );
        assert_eq!(
            encode(&CtaVesaDisplayDevice {
                interface: CtaVesaDisplayInterface::Reserved {
                    code: 16,
                    detail: 0,
                },
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "interface_code",
                value: 16,
                maximum: 15,
            })
        );
        assert_eq!(
            encode(&CtaVesaDisplayDevice {
                min_clock_mhz: 64,
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "min_clock_mhz",
                value: 64,
                maximum: 63,
            })
        );
        assert_eq!(
            encode(&CtaVesaDisplayDevice {
                max_clock_mhz: 1024,
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaU16Field {
                field: "max_clock_mhz",
                value: 1024,
                maximum: 1023,
            })
        );
        assert_eq!(
            encode(&CtaVesaDisplayDevice {
                additional_primaries: vec![CtaVesaChromaticity { x_raw: 1, y_raw: 1 }; 4],
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "additional_primaries",
                value: 4,
                maximum: 3,
            })
        );
        assert_eq!(
            encode(&CtaVesaDisplayDevice {
                additional_primaries: vec![CtaVesaChromaticity {
                    x_raw: 1024,
                    y_raw: 1,
                }],
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaU16Field {
                field: "chromaticity_x",
                value: 1024,
                maximum: 1023,
            })
        );
        assert_eq!(
            encode(&CtaVesaDisplayDevice {
                interface_color_depth_bpc: 0,
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "interface_color_depth_bpc",
                value: 0,
                maximum: 16,
            })
        );
        assert_eq!(
            encode(&CtaVesaDisplayDevice {
                response_time_ms: 128,
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "response_time_ms",
                value: 128,
                maximum: 127,
            })
        );
        assert_eq!(
            encode(&CtaVesaDisplayDevice {
                frame_rate_deviation_fps: 64,
                ..base.clone()
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "frame_rate_deviation_fps",
                value: 64,
                maximum: 63,
            })
        );
        assert_eq!(
            encode(&CtaVesaDisplayDevice {
                horizontal_overscan_percent: 16,
                ..base
            }),
            Err(ExtensionWriteError::InvalidCtaField {
                field: "horizontal_overscan_percent",
                value: 16,
                maximum: 15,
            })
        );

        let extension = EdidBlock::from_cta_data_blocks(3, &[block]).unwrap();
        assert_eq!(extension.cta_vesa_display_device_blocks().unwrap().len(), 1);
    }
}
