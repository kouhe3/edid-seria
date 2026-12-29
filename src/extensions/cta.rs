use super::{
    DisplayIdDataBlock, DisplayIdDataBlockView, DisplayIdDetailedTiming, DisplayIdTypeXTiming,
    ExtensionError, ExtensionWriteError,
};

/// Parsed CTA-861 extension block header and capability flags (Bytes 1-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaHeader {
    /// CTA-861 extension revision byte (typically 3).
    pub revision: u8,
    /// Byte offset where 18-byte Detailed Timing Descriptors start, or 0 if no DTDs.
    pub dtd_offset: u8,
    /// Total number of Native DTDs in this block (from byte 3 bits 0..3).
    pub native_dtd_count: u8,
    /// IT video formats are underscanned by default (byte 3 bit 7).
    pub underscan: bool,
    /// Basic Audio is supported (byte 3 bit 6).
    pub basic_audio: bool,
    /// YCbCr 4:4:4 is supported (byte 3 bit 5).
    pub ycbcr_444: bool,
    /// YCbCr 4:2:2 is supported (byte 3 bit 4).
    pub ycbcr_422: bool,
}

/// A CTA Speaker Allocation Data Block (Tag 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaSpeakerAllocation {
    /// Raw 3-byte speaker allocation payload bitmask.
    pub raw_mask: [u8; 3],
}

impl CtaSpeakerAllocation {
    /// Front Left / Front Right (FL/FR, byte 0 bit 0).
    #[must_use]
    pub const fn front_left_right(self) -> bool {
        self.raw_mask[0] & 0x01 != 0
    }

    /// Low Frequency Effects / Subwoofer (LFE, byte 0 bit 1).
    #[must_use]
    pub const fn lfe(self) -> bool {
        self.raw_mask[0] & 0x02 != 0
    }

    /// Front Center (FC, byte 0 bit 2).
    #[must_use]
    pub const fn front_center(self) -> bool {
        self.raw_mask[0] & 0x04 != 0
    }

    /// Rear Left / Rear Right (RL/RR, byte 0 bit 3).
    #[must_use]
    pub const fn rear_left_right(self) -> bool {
        self.raw_mask[0] & 0x08 != 0
    }

    /// Rear Center (RC, byte 0 bit 4).
    #[must_use]
    pub const fn rear_center(self) -> bool {
        self.raw_mask[0] & 0x10 != 0
    }

    /// Front Left Center / Front Right Center (FLC/FRC, byte 0 bit 5).
    #[must_use]
    pub const fn front_left_right_center(self) -> bool {
        self.raw_mask[0] & 0x20 != 0
    }

    /// Rear Left Center / Rear Right Center (RLC/RRC, byte 0 bit 6).
    #[must_use]
    pub const fn rear_left_right_center(self) -> bool {
        self.raw_mask[0] & 0x40 != 0
    }

    /// Front Left Wide / Front Right Wide (FLW/FRW, byte 1 bit 0).
    #[must_use]
    pub const fn front_left_right_wide(self) -> bool {
        self.raw_mask[1] & 0x01 != 0
    }

    /// Front Left High / Front Right High (FLH/FRH, byte 1 bit 1).
    #[must_use]
    pub const fn front_left_right_high(self) -> bool {
        self.raw_mask[1] & 0x02 != 0
    }

    /// Top Center (TC, byte 1 bit 2).
    #[must_use]
    pub const fn top_center(self) -> bool {
        self.raw_mask[1] & 0x04 != 0
    }

    /// Front Center High (FCH, byte 1 bit 3).
    #[must_use]
    pub const fn front_center_high(self) -> bool {
        self.raw_mask[1] & 0x08 != 0
    }
}

/// A CTA Colorimetry Data Block (Extended Tag 0x05).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaColorimetry {
    /// xvYCC601 color space support (byte 1 bit 0).
    pub xvycc601: bool,
    /// xvYCC709 color space support (byte 1 bit 1).
    pub xvycc709: bool,
    /// sYCC601 color space support (byte 1 bit 2).
    pub sycc601: bool,
    /// AdobeYCC601 color space support (byte 1 bit 3).
    pub adobe_ycc601: bool,
    /// AdobeRGB color space support (byte 1 bit 4).
    pub adobe_rgb: bool,
    /// BT2020CYCC color space support (byte 1 bit 5).
    pub bt2020_cycc: bool,
    /// BT2020YCC color space support (byte 1 bit 6).
    pub bt2020_ycc: bool,
    /// BT2020RGB color space support (byte 1 bit 7).
    pub bt2020_rgb: bool,
    /// Colorimetry byte 2 flags: bit 0 is Gamut Boundary Description Metadata
    /// Profile P0, bits 1..3 are reserved, bit 4 is Default, bit 5 is sRGB,
    /// bit 6 is ICtCp, and bit 7 is ST2113RGB.
    pub md_flags: u8,
}

impl CtaColorimetry {
    /// Return whether Gamut Boundary Description Metadata Profile P0 is supported.
    #[must_use]
    pub const fn supports_gamut_boundary_p0(&self) -> bool {
        self.md_flags & 0x01 != 0
    }

    /// Return whether Default colorimetry is supported.
    #[must_use]
    pub const fn supports_default(&self) -> bool {
        self.md_flags & 0x10 != 0
    }

    /// Return whether sRGB colorimetry is supported.
    #[must_use]
    pub const fn supports_srgb(&self) -> bool {
        self.md_flags & 0x20 != 0
    }

    /// Return whether ICtCp colorimetry is supported.
    #[must_use]
    pub const fn supports_ictcp(&self) -> bool {
        self.md_flags & 0x40 != 0
    }

    /// Return whether ST2113RGB colorimetry is supported.
    #[must_use]
    pub const fn supports_st2113_rgb(&self) -> bool {
        self.md_flags & 0x80 != 0
    }
}

/// One Short Video Reference entry in a CTA Video Format Preference Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaVideoFormatPreferenceReference {
    /// A Video Identification Code reference (SVR values 1..=127 and 193..=253).
    Vic(u8),
    /// A Detailed Timing Descriptor number reference (SVR values 129..=144 give DTD numbers 1..=16).
    Dtd(u8),
    /// A reserved or unused SVR value, preserved verbatim.
    Reserved(u8),
}

/// A CTA-861 Video Format Preference Data Block (extended tag `0x0D`).
///
/// The payload bytes are Short Video References (SVRs) in preference order.
/// Every byte is preserved verbatim; use [`Self::references`] to classify the
/// SVRs as VIC references, DTD number references, or reserved values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaVideoFormatPreference {
    /// Short Video Reference bytes in preference order.
    pub svrs: Vec<u8>,
}

impl CtaVideoFormatPreference {
    /// Classify one Short Video Reference byte.
    ///
    /// Values 1..=127 and 193..=253 reference VICs, values 129..=144
    /// reference DTD numbers 1..=16, and all other values are reserved.
    #[must_use]
    pub const fn classify_svr(svr: u8) -> CtaVideoFormatPreferenceReference {
        if (svr >= 1 && svr <= 127) || (svr >= 193 && svr <= 253) {
            CtaVideoFormatPreferenceReference::Vic(svr)
        } else if svr >= 129 && svr <= 144 {
            CtaVideoFormatPreferenceReference::Dtd(svr - 128)
        } else {
            CtaVideoFormatPreferenceReference::Reserved(svr)
        }
    }

    /// Classify all Short Video References in preference order.
    #[must_use]
    pub fn references(&self) -> Vec<CtaVideoFormatPreferenceReference> {
        self.svrs
            .iter()
            .map(|&svr| Self::classify_svr(svr))
            .collect()
    }
}

/// Channel layout in a CTA HDMI Audio Data Block 3D speaker allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaHdmiAudio3dLayout {
    /// 10.2 channels (code 1).
    Layout10_2,
    /// 22.2 channels (code 2).
    Layout22_2,
    /// 30.2 channels (code 3).
    Layout30_2,
    /// A reserved code, preserved verbatim.
    Reserved(u8),
}

impl CtaHdmiAudio3dLayout {
    /// Decode the 4-bit layout code from the high nibble of the allocation byte.
    #[must_use]
    pub const fn from_code(code: u8) -> Self {
        match code {
            1 => Self::Layout10_2,
            2 => Self::Layout22_2,
            3 => Self::Layout30_2,
            other => Self::Reserved(other),
        }
    }

    /// Return the 4-bit layout code.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Layout10_2 => 1,
            Self::Layout22_2 => 2,
            Self::Layout30_2 => 3,
            Self::Reserved(code) => code,
        }
    }
}

/// The 3D speaker allocation descriptor ending a CTA HDMI Audio Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaHdmiAudio3dSpeakerAllocation {
    /// Speaker presence bitmask, using the Speaker Allocation Data Block layout.
    pub speakers: CtaSpeakerAllocation,
    /// 3D channel layout.
    pub layout: CtaHdmiAudio3dLayout,
}

/// A CTA-861 HDMI Audio Data Block (extended tag `0x12`).
///
/// The block advertises HDMI Multi-Stream Audio and HDMI 3D Audio. Its first
/// data byte holds the maximum stream count minus one in bits 1..0 and the MS
/// NonMixed flag in bit 2; the second holds the 3D descriptor count in bits
/// 2..0. Each 3D descriptor is four bytes with the same fields as a Short
/// Audio Descriptor but up to 32 channels; when descriptors are present, a
/// four-byte 3D speaker allocation follows them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaHdmiAudio {
    /// Maximum simultaneous audio streams (1..=4, encoded as value minus one).
    pub max_streams: u8,
    /// Supports Multi-Stream NonMixed audio (byte 1 bit 2).
    pub ms_non_mixed: bool,
    /// HDMI 3D Audio descriptors in source order.
    pub descriptors_3d: Vec<CtaAudioDescriptor>,
    /// 3D speaker allocation, present exactly when `descriptors_3d` is non-empty.
    pub speaker_allocation_3d: Option<CtaHdmiAudio3dSpeakerAllocation>,
    /// Original extended-tag-prefixed payload (`[0x12, ...]`).
    pub raw: Vec<u8>,
}

/// A CTA Video Capability Data Block (Extended Tag 0x00).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaVideoCapability {
    /// Selectable RGB Quantization Range (Q, bit 7).
    pub selectable_quantization_range_rgb: bool,
    /// Selectable YCC Quantization Range (QS, bit 6).
    pub selectable_quantization_range_ycc: bool,
    /// Preferred Timing overscan/underscan behavior (PT, bits 5..4).
    pub pt_behavior: u8,
    /// IT Video overscan/underscan behavior (IT, bits 3..2).
    pub it_behavior: u8,
    /// CE Video overscan/underscan behavior (CE, bits 1..0).
    pub ce_behavior: u8,
}

/// A CTA data block with its three-bit tag and raw payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaDataBlock {
    /// CTA data-block tag.
    pub tag: u8,
    /// Data-block payload without the header byte.
    pub payload: Vec<u8>,
}

/// CTA-861 audio coding format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CtaAudioFormat {
    /// Linear PCM (code 1).
    Lpcm,
    /// AC-3 (code 2).
    Ac3,
    /// MPEG-1, layers 1 & 2 (code 3).
    Mpeg1,
    /// MPEG-1 layer 3 / MP3 (code 4).
    Mp3,
    /// MPEG-2 multichannel (code 5).
    Mpeg2,
    /// AAC LC (code 6).
    AacLc,
    /// DTS (code 7).
    Dts,
    /// ATRAC (code 8).
    Atrac,
    /// One Bit Audio (code 9).
    OneBitAudio,
    /// Enhanced AC-3 / DD+ (code 10).
    EnhancedAc3,
    /// DTS-HD (code 11).
    DtsHd,
    /// MAT / MLP (code 12).
    MatMlp,
    /// DST (code 13).
    Dst,
    /// WMA Pro (code 14).
    WmaPro,
    /// Extended audio format (code 15); the format code is in the third byte.
    Extended,
    /// Reserved / unknown code (0 or > 15).
    Reserved,
}

/// A CTA Short Audio Descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaAudioDescriptor {
    /// CTA audio coding format, 1 = LPCM.
    pub format: u8,
    /// Maximum channel count.
    pub channels: u8,
    /// Supported sample-rate bit mask (bit0=32k, bit1=44.1k, bit2=48k,
    /// bit3=88.2k, bit4=96k, bit5=176.4k, bit6=192k).
    pub sample_rates: u8,
    /// Format-specific third byte.
    pub format_specific: u8,
}

impl CtaAudioDescriptor {
    /// Map the raw format code to a typed [`CtaAudioFormat`].
    #[must_use]
    pub const fn format_kind(&self) -> CtaAudioFormat {
        match self.format {
            1 => CtaAudioFormat::Lpcm,
            2 => CtaAudioFormat::Ac3,
            3 => CtaAudioFormat::Mpeg1,
            4 => CtaAudioFormat::Mp3,
            5 => CtaAudioFormat::Mpeg2,
            6 => CtaAudioFormat::AacLc,
            7 => CtaAudioFormat::Dts,
            8 => CtaAudioFormat::Atrac,
            9 => CtaAudioFormat::OneBitAudio,
            10 => CtaAudioFormat::EnhancedAc3,
            11 => CtaAudioFormat::DtsHd,
            12 => CtaAudioFormat::MatMlp,
            13 => CtaAudioFormat::Dst,
            14 => CtaAudioFormat::WmaPro,
            15 => CtaAudioFormat::Extended,
            _ => CtaAudioFormat::Reserved,
        }
    }

    /// Return whether the given nominal sample rate in kHz is supported.
    ///
    /// Valid `khz` values are 32, 44, 48, 88, 96, 176, and 192 (44 / 88 / 176
    /// denote the 44.1 / 88.2 / 176.4 kHz rates).
    #[must_use]
    pub const fn supports_sample_rate(&self, khz: u16) -> bool {
        let bit = match khz {
            32 => 0,
            44 => 1,
            48 => 2,
            88 => 3,
            96 => 4,
            176 => 5,
            192 => 6,
            _ => return false,
        };
        self.sample_rates & (1 << bit) != 0
    }

    /// Return the LPCM sample sizes in bits (a subset of 16, 20, 24), or empty
    /// when this descriptor is not LPCM.
    #[must_use]
    pub const fn lpcm_sample_size_bits(&self) -> &'static [u8] {
        if self.format != 1 {
            return &[];
        }
        // LPCM: byte2 bit0=16, bit1=20, bit2=24 (bits 7..3 reserved).
        match self.format_specific & 0x07 {
            0b000 => &[],
            0b001 => &[16],
            0b010 => &[20],
            0b011 => &[16, 20],
            0b100 => &[24],
            0b101 => &[16, 24],
            0b110 => &[20, 24],
            0b111 => &[16, 20, 24],
            // Unreachable after the `& 0x07` mask; a safe empty default.
            _ => &[],
        }
    }

    /// Return whether the LPCM descriptor supports the given sample size in bits.
    pub const fn lpcm_supports_sample_size(&self, bits: u8) -> bool {
        if self.format != 1 {
            return false;
        }
        let mask = match bits {
            16 => 0b001,
            20 => 0b010,
            24 => 0b100,
            _ => return false,
        };
        self.format_specific & mask != 0
    }
}

/// A CTA-861 HDR Dynamic Metadata entry.
///
/// Each entry is `[type_len][type_lo][type_hi][data...]`. The complete
/// type-specific bytes are kept verbatim in `data` so unknown fields survive a
/// typed round-trip; `version` and the SL-HDR flags are read-only views over it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaHdrDynamicMetadataEntry {
    /// HDR dynamic metadata type (e.g. 1 = ST 2094-10, 2 = SL-HDR, 4 = ST 2094-40).
    pub metadata_type: u16,
    /// Complete type-specific payload bytes (bytes after the 2-byte type).
    pub data: Vec<u8>,
    /// Original complete entry bytes (type_len byte + 2-byte type + data).
    pub raw: Vec<u8>,
}

impl CtaHdrDynamicMetadataEntry {
    /// Return the version for types 1, 2, and 4 (low nibble of the first data byte),
    /// or `None` for other types or empty payload.
    #[must_use]
    pub fn version(&self) -> Option<u8> {
        if matches!(self.metadata_type, 1 | 2 | 4) && !self.data.is_empty() {
            Some(self.data[0] & 0x0F)
        } else {
            None
        }
    }

    /// Whether SL-HDR1 (ETSI TS 103 433-1) is supported (type 2, version >= 1).
    #[must_use]
    pub fn sl_hdr1(&self) -> bool {
        self.sl_flag(0x10)
    }

    /// Whether SL-HDR2 (ETSI TS 103 433-2) is supported (type 2, version >= 1).
    #[must_use]
    pub fn sl_hdr2(&self) -> bool {
        self.sl_flag(0x20)
    }

    /// Whether SL-HDR3 (ETSI TS 103 433-3) is supported (type 2, version >= 1).
    #[must_use]
    pub fn sl_hdr3(&self) -> bool {
        self.sl_flag(0x40)
    }

    fn sl_flag(&self, mask: u8) -> bool {
        self.metadata_type == 2
            && self.version().is_some_and(|v| v >= 1)
            && !self.data.is_empty()
            && (self.data[0] & mask != 0)
    }
}

/// A CTA Video Data Block entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaVideoMode {
    /// CEA/CTA Video Identification Code without the native bit.
    pub vic: u8,
    /// Whether this entry is marked native.
    pub native: bool,
}

/// A CTA Vendor-Specific Data Block (Tag 3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CtaVendorSpecificBlock {
    /// HDMI 1.4b VSDB (IEEE OUI 0x000C03).
    Hdmi14b {
        /// Source Physical Address (CEC A.B.C.D).
        physical_address: [u8; 2],
        /// Maximum TMDS clock in MHz, if specified.
        max_tmds_clock_mhz: Option<u16>,
        /// Deep Color support flags (byte 5).
        deep_color_flags: u8,
        /// Latency and video feature flags (byte 7).
        feature_flags: u8,
        /// Original payload including the 3-byte OUI.
        raw: Vec<u8>,
    },
    /// HDMI Forum (HDMI 2.0+) VSDB (IEEE OUI 0xC45DD8).
    HdmiForum {
        /// HF-VSDB version (usually 1).
        version: u8,
        /// Maximum TMDS character rate in MHz, if specified (5 MHz units).
        max_tmds_character_rate_mhz: Option<u16>,
        /// SCDC and scrambling capability flags (byte 5).
        scdc_flags: u8,
        /// Maximum Fixed Rate Link rate code (0..=6), if present (byte 6 bits 7..4).
        max_frl_rate: Option<u8>,
        /// Deep Color 4:2:0 and UHD VIC support flags (byte 6 low nibble).
        deep_color_420_flags: u8,
        /// VRR, ALLM, FVA, and gaming capability flags (byte 7), if present.
        vrr_flags: Option<u8>,
        /// Minimum supported VRR refresh rate in Hz (byte 8 bits 0..5), if present.
        vrr_min_hz: Option<u8>,
        /// Maximum supported VRR refresh rate in Hz (byte 8 bits 6..7 + byte 9), if present.
        vrr_max_hz: Option<u16>,
        /// DSC 1.2 capability flags (byte 10), if present.
        dsc_flags: Option<u8>,
        /// DSC max slices and max FRL rate (byte 11), if present.
        dsc_max_slices: Option<u8>,
        /// DSC total chunk kbytes (byte 12), if present.
        dsc_total_chunk_kbytes: Option<u8>,
        /// Original payload including the 3-byte OUI.
        raw: Vec<u8>,
    },
    /// AMD FreeSync VSDB (IEEE OUI 0x00001A).
    AmdFreeSync {
        /// FreeSync block version.
        version: u8,
        /// Minimum supported refresh rate in Hz, if specified.
        min_refresh_hz: Option<u8>,
        /// Maximum supported refresh rate in Hz, if specified.
        max_refresh_hz: Option<u16>,
        /// FreeSync capability flags (LFC, Native Color Space, etc.).
        flags: u8,
        /// Original payload including the 3-byte OUI.
        raw: Vec<u8>,
    },
    /// Dolby Vision VSDB (IEEE OUI 0x00D046).
    DolbyVision {
        /// Dolby Vision version byte.
        version: u8,
        /// Original payload including the 3-byte OUI.
        raw: Vec<u8>,
    },
    /// Any other Vendor-Specific Data Block.
    Other {
        /// 24-bit IEEE Organizationally Unique Identifier in Little-Endian byte order.
        oui: [u8; 3],
        /// Payload bytes after the 3-byte OUI.
        payload: Vec<u8>,
    },
}

impl CtaVendorSpecificBlock {
    /// Return whether this VSDB represents HDMI Forum with ALLM (Auto Low Latency Mode).
    #[must_use]
    pub fn is_allm_supported(&self) -> bool {
        match self {
            Self::HdmiForum { vrr_flags, .. } => vrr_flags.is_some_and(|f| (f & (1 << 1)) != 0),
            _ => false,
        }
    }

    /// Return whether this VSDB represents HDMI Forum with Fast Vactive (FVA).
    #[must_use]
    pub fn is_fva_supported(&self) -> bool {
        match self {
            Self::HdmiForum { vrr_flags, .. } => vrr_flags.is_some_and(|f| (f & (1 << 2)) != 0),
            _ => false,
        }
    }

    /// Return whether this VSDB represents HDMI Forum with Cinema VRR.
    #[must_use]
    pub fn is_cinema_vrr_supported(&self) -> bool {
        match self {
            Self::HdmiForum { vrr_flags, .. } => vrr_flags.is_some_and(|f| (f & (1 << 4)) != 0),
            _ => false,
        }
    }
}

/// CIE chromaticity coordinates stored as fractions of 4096.
///
/// Dolby Vision version 1 and 2 VSVDBs encode primaries on a 1/256 grid; those
/// values are scaled by 16 so every version shares the 1/4096 representation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaDolbyVisionChromaticity {
    /// CIE x coordinate (numerator over 4096).
    pub x: u16,
    /// CIE y coordinate (numerator over 4096).
    pub y: u16,
}

/// Dolby Vision interface selection (VSVDB version 2, byte 2 bits 1..0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaDolbyVisionInterface {
    /// Low-Latency.
    LowLatency,
    /// Low-Latency + Low-Latency-HDMI.
    LowLatencyHdmi,
    /// Standard + Low-Latency.
    StandardLowLatency,
    /// Standard + Low-Latency + Low-Latency-HDMI.
    StandardLowLatencyHdmi,
}

impl CtaDolbyVisionInterface {
    const fn from_code(code: u8) -> Self {
        match code & 0x03 {
            0 => Self::LowLatency,
            1 => Self::LowLatencyHdmi,
            2 => Self::StandardLowLatency,
            _ => Self::StandardLowLatencyHdmi,
        }
    }

    const fn to_code(self) -> u8 {
        match self {
            Self::LowLatency => 0,
            Self::LowLatencyHdmi => 1,
            Self::StandardLowLatency => 2,
            Self::StandardLowLatencyHdmi => 3,
        }
    }
}

/// Dolby Vision 10/12-bit 4:4:4 support (VSVDB version 2, byte 3 bit 0 and byte 4 bit 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaDolbyVisionDeepColor {
    /// 10-bit and 12-bit 4:4:4 not supported.
    NotSupported,
    /// 10-bit 4:4:4 supported.
    Bit10,
    /// 12-bit 4:4:4 supported.
    Bit12,
    /// Reserved code, preserved verbatim.
    Reserved,
}

/// Dolby Vision VSVDB version 0 (IEEE OUI 00-D0-46, wire bytes `46-D0-00`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaDolbyVisionV0 {
    /// Supports YUV 4:2:2 12-bit (byte 0 bit 0).
    pub supports_yuv422_12bit: bool,
    /// Supports 2160p60 (byte 0 bit 1).
    pub supports_2160p60: bool,
    /// Supports global dimming (byte 0 bit 2).
    pub supports_global_dimming: bool,
    /// Red primary (4x 12-bit coordinates, numerator over 4096).
    pub red: CtaDolbyVisionChromaticity,
    /// Green primary.
    pub green: CtaDolbyVisionChromaticity,
    /// Blue primary.
    pub blue: CtaDolbyVisionChromaticity,
    /// White point.
    pub white: CtaDolbyVisionChromaticity,
    /// Target minimum PQ code (12-bit).
    pub target_min_pq: u16,
    /// Target maximum PQ code (12-bit).
    pub target_max_pq: u16,
    /// DM major version (byte 16 high nibble).
    pub dm_version_major: u8,
    /// DM minor version (byte 16 low nibble).
    pub dm_version_minor: u8,
    /// Original extended-tag-prefixed payload.
    pub raw: Vec<u8>,
}

/// Dolby Vision VSVDB version 1 (IEEE OUI 00-D0-46, wire bytes `46-D0-00`).
///
/// When the vendor payload is exactly 10 bytes (block payload 14 bytes),
/// primaries are six 8-bit fractions at vendor bytes 4..10. Otherwise the
/// packed "unique primaries" layout in vendor bytes 3..7 is used. Both are
/// normalized to the 1/4096 [`CtaDolbyVisionChromaticity`] grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaDolbyVisionV1 {
    /// Supports YUV 4:2:2 12-bit (byte 0 bit 0).
    pub supports_yuv422_12bit: bool,
    /// Supports 2160p60 (byte 0 bit 1).
    pub supports_2160p60: bool,
    /// Supports global dimming (byte 1 bit 0).
    pub supports_global_dimming: bool,
    /// Dolby Vision DM major version (2 + 3-bit encoded code, range 2..=9).
    pub dm_version: u8,
    /// Uses P3-D65 colorimetry when true, ITU-R BT.709 otherwise (byte 2 bit 0).
    pub p3d65_colorimetry: bool,
    /// Standard + Low Latency when true, only Standard otherwise (byte 3 bit 0).
    pub supports_low_latency: bool,
    /// Target minimum luminance code (7-bit; cd/m² = (code / 127)^2).
    pub target_min_luminance_code: u8,
    /// Target maximum luminance code (7-bit; cd/m² = 100 + code * 50).
    pub target_max_luminance_code: u8,
    /// Red primary.
    pub red: CtaDolbyVisionChromaticity,
    /// Green primary.
    pub green: CtaDolbyVisionChromaticity,
    /// Blue primary.
    pub blue: CtaDolbyVisionChromaticity,
    /// Original extended-tag-prefixed payload.
    pub raw: Vec<u8>,
}

/// Dolby Vision VSVDB version 2 (IEEE OUI 00-D0-46, wire bytes `46-D0-00`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaDolbyVisionV2 {
    /// Supports YUV 4:2:2 12-bit (byte 0 bit 0).
    pub supports_yuv422_12bit: bool,
    /// Supports Backlight Control (byte 0 bit 1).
    pub supports_backlight_control: bool,
    /// Supports global dimming (byte 1 bit 2).
    pub supports_global_dimming: bool,
    /// Dolby Vision DM major version (2 + 3-bit encoded code, range 2..=9).
    pub dm_version: u8,
    /// Backlight minimum luminance in cd/m² (25, 50, 75, or 100).
    pub backlight_min_luminance_nits: u8,
    /// Interface selection (byte 2 bits 1..0).
    pub interface: CtaDolbyVisionInterface,
    /// 10/12-bit 4:4:4 support (byte 3 bit 0 and byte 4 bit 0).
    pub deep_color_444: CtaDolbyVisionDeepColor,
    /// Target minimum PQ code (20 * 5-bit field, range 0..=620).
    pub target_min_pq: u16,
    /// Target maximum PQ code (2055 + 65 * 5-bit field, range 2055..=4070).
    pub target_max_pq: u16,
    /// Red primary.
    pub red: CtaDolbyVisionChromaticity,
    /// Green primary.
    pub green: CtaDolbyVisionChromaticity,
    /// Blue primary.
    pub blue: CtaDolbyVisionChromaticity,
    /// Original extended-tag-prefixed payload.
    pub raw: Vec<u8>,
}

/// Decoded Dolby Vision VSVDB payloads (IEEE OUI 00-D0-46).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CtaDolbyVisionVsvdb {
    /// Version 0.
    V0(CtaDolbyVisionV0),
    /// Version 1.
    V1(CtaDolbyVisionV1),
    /// Version 2.
    V2(CtaDolbyVisionV2),
}

/// HDR10+ VSVDB (IEEE OUI 90-84-8B, wire bytes `8B-84-90`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaHdr10PlusVsvdb {
    /// Application version (byte 0 bits 1..0).
    pub application_version: u8,
    /// Full-frame peak luminance index (byte 0 bits 3..2).
    pub full_frame_peak_luminance_index: u8,
    /// Peak luminance index (byte 0 bits 7..4).
    pub peak_luminance_index: u8,
    /// Original extended-tag-prefixed payload.
    pub raw: Vec<u8>,
}

/// A CTA Vendor-Specific Video Data Block (extended tag `0x01`).
///
/// OUI bytes are kept in wire order. Dolby Vision versions 0..=2 and HDR10+
/// are decoded into typed fields; any other vendor OUI, and Dolby Vision
/// versions above 2, keep the OUI and vendor payload verbatim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CtaVendorSpecificVideoBlock {
    /// Dolby Vision VSVDB (IEEE OUI `00-D0-46`).
    DolbyVision(CtaDolbyVisionVsvdb),
    /// HDR10+ VSVDB (IEEE OUI `90-84-8B`).
    Hdr10Plus(CtaHdr10PlusVsvdb),
    /// Any other vendor-specific video block.
    Other {
        /// IEEE OUI bytes exactly as stored in the block.
        oui: [u8; 3],
        /// Vendor payload bytes after the 3-byte OUI.
        payload: Vec<u8>,
    },
}

/// Dolby Audio Vendor-Specific Audio Data Block (IEEE OUI `00-D0-46`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaDolbyAudio {
    /// VSADB version (1 + the low three bits of byte 0).
    pub version: u8,
    /// Headphone playback only (byte 0 bit 7).
    pub headphone_playback_only: bool,
    /// Height speaker zone present (byte 0 bit 6).
    pub height_speaker_zone_present: bool,
    /// Surround speaker zone present (byte 0 bit 5).
    pub surround_speaker_zone_present: bool,
    /// Center speaker zone present (byte 0 bit 4).
    pub center_speaker_zone_present: bool,
    /// Supports Dolby MAT PCM decoding at 48 kHz only and does not support
    /// TrueHD (byte 1 bit 0).
    pub mat_pcm_48khz_only: bool,
    /// Original extended-tag-prefixed payload.
    pub raw: Vec<u8>,
}

/// A CTA Vendor-Specific Audio Data Block (extended tag `0x11`).
///
/// OUI bytes are kept in wire order. Dolby Audio blocks are decoded into
/// typed fields; any other vendor OUI keeps the OUI and remaining payload
/// verbatim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CtaVendorSpecificAudioBlock {
    /// Dolby Audio VSADB (IEEE OUI `00-D0-46`).
    Dolby(CtaDolbyAudio),
    /// Any other vendor-specific audio block.
    Other {
        /// IEEE OUI bytes exactly as stored in the block.
        oui: [u8; 3],
        /// Vendor payload bytes after the 3-byte OUI.
        payload: Vec<u8>,
    },
}

/// HDMI Forum EDID Extension Override Data Block (extended tag `0x78`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaHdmiForumEeodb {
    /// EDID extension block count override.
    pub extension_count: u8,
    /// Original extended-tag-prefixed payload.
    pub raw: Vec<u8>,
}

/// An entry in a CTA InfoFrame Data Block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaInfoFrameEntry {
    /// InfoFrame type code (low five bits of the entry byte).
    pub info_frame_type: u8,
    /// Vendor OUI bytes for Vendor-Specific InfoFrames (type 1), in wire order.
    pub oui: Option<[u8; 3]>,
    /// Original entry bytes (`[type, oui...]` for VSIF, `[type]` otherwise).
    pub raw: Vec<u8>,
}

/// CTA InfoFrame Data Block (extended tag `0x20`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaInfoFrameDataBlock {
    /// Number of Vendor-Specific InfoFrames (byte 1).
    pub vsif_count: u8,
    /// Optional header bytes following the VSIF count.
    pub header: Vec<u8>,
    /// InfoFrame entries in source order.
    pub entries: Vec<CtaInfoFrameEntry>,
    /// Original extended-tag-prefixed payload.
    pub raw: Vec<u8>,
}

impl CtaInfoFrameDataBlock {
    /// Header length in bytes (high three bits of byte 0, 0..=7).
    #[must_use]
    pub fn header_length(&self) -> u8 {
        self.header.len() as u8
    }
}

/// HDMI Forum Sink Capability Data Block (extended tag `0x79`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaHdmiForumSinkCapability {
    /// SCDB version (usually 1).
    pub version: u8,
    /// Maximum TMDS character rate in MHz, if specified (5 MHz units).
    pub max_tmds_character_rate_mhz: Option<u16>,
    /// SCDC and scrambling capability flags.
    pub scdc_flags: u8,
    /// Maximum Fixed Rate Link rate code (0..=6), if present.
    pub max_frl_rate: Option<u8>,
    /// Deep Color 4:2:0 and UHD VIC support flags (low nibble of byte 3).
    pub deep_color_420_flags: u8,
    /// VRR, ALLM, FVA, and gaming capability flags (byte 4), if present.
    pub vrr_flags: Option<u8>,
    /// Minimum supported VRR refresh rate in Hz (byte 5 bits 0..5), if present.
    pub vrr_min_hz: Option<u8>,
    /// Maximum supported VRR refresh rate in Hz (byte 5 bits 6..7 + byte 6), if present.
    pub vrr_max_hz: Option<u16>,
    /// DSC 1.2 capability flags (byte 7), if present.
    pub dsc_flags: Option<u8>,
    /// DSC max slices and max FRL rate (byte 8), if present.
    pub dsc_max_slices: Option<u8>,
    /// DSC total chunk kbytes (byte 9), if present.
    pub dsc_total_chunk_kbytes: Option<u8>,
    /// Original extended-tag-prefixed payload.
    pub raw: Vec<u8>,
}

/// Typed read-only views for CTA data blocks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CtaDataBlockView {
    /// Video Data Block entries.
    Video {
        /// Video Identification Code entries.
        modes: Vec<CtaVideoMode>,
    },
    /// Short Audio Descriptor entries.
    Audio {
        /// Audio descriptors in source order.
        descriptors: Vec<CtaAudioDescriptor>,
    },
    /// Speaker Allocation Data Block (Tag 4).
    SpeakerAllocation(CtaSpeakerAllocation),
    /// Vendor-Specific Data Block (Tag 3).
    VendorSpecific(CtaVendorSpecificBlock),
    /// Extended CTA data block.
    Extended(CtaExtendedDataBlockView),
    /// Any CTA tag not modeled by this version.
    Unknown {
        /// Three-bit CTA data-block tag.
        tag: u8,
        /// Uninterpreted payload bytes.
        payload: Vec<u8>,
    },
}
/// Typed views for selected CTA extended data blocks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CtaExtendedDataBlockView {
    /// Video Capability Data Block, extended tag 0x00.
    VideoCapability(CtaVideoCapability),
    /// Vendor-Specific Video Data Block, extended tag 0x01.
    VendorSpecificVideo(CtaVendorSpecificVideoBlock),
    /// Vendor-Specific Audio Data Block, extended tag 0x11.
    VendorSpecificAudio(CtaVendorSpecificAudioBlock),
    /// VESA Display Device Data Block, extended tag 0x02.
    VesaDisplayDevice(CtaVesaDisplayDevice),
    /// Colorimetry Data Block, extended tag 0x05.
    Colorimetry(CtaColorimetry),
    /// CTA-861 HDR Static Metadata Data Block, extended tag 0x06.
    HdrStaticMetadata {
        /// Supported EOTF flags.
        eotf_flags: u8,
        /// Supported static metadata descriptor flags.
        metadata_descriptor_flags: u8,
        /// Optional desired content maximum luminance byte.
        max_luminance: Option<u8>,
        /// Optional frame-average maximum luminance byte.
        max_frame_average_luminance: Option<u8>,
        /// Optional minimum luminance byte.
        min_luminance: Option<u8>,
        /// Original extended-tag-prefixed payload.
        raw: Vec<u8>,
    },
    /// CTA-861 HDR Dynamic Metadata Data Block, extended tag 0x07.
    HdrDynamicMetadata {
        /// Dynamic HDR metadata entries in source order.
        entries: Vec<CtaHdrDynamicMetadataEntry>,
        /// Original extended-tag-prefixed payload.
        raw: Vec<u8>,
    },
    /// CTA-861 Video Format Preference Data Block, extended tag 0x0D.
    VideoFormatPreference(CtaVideoFormatPreference),
    /// YCbCr 4:2:0 Video Data Block, extended tag 0x0E.
    Y420Video {
        /// 4:2:0-only Video Identification Code entries.
        modes: Vec<CtaVideoMode>,
    },
    /// YCbCr 4:2:0 Capability Map Data Block, extended tag 0x0F.
    Y420CapabilityMap {
        /// Original extended-tag-prefixed payload.
        raw: Vec<u8>,
    },
    /// CTA Native Video Resolution Data Block, extended tag 0x08.
    NativeVideoResolution(CtaNativeVideoResolution),
    /// CTA-861 HDMI Audio Data Block, extended tag 0x12.
    HdmiAudio(CtaHdmiAudio),
    /// CTA-861 Room Configuration Data Block, extended tag 0x13.
    RoomConfiguration(CtaRoomConfiguration),
    /// CTA-861 Speaker Location Data Block, extended tag 0x14.
    SpeakerLocation(CtaSpeakerLocationDataBlock),
    /// CTA Adaptive-Sync Data Block, extended tag 0x1A.
    AdaptiveSync(CtaAdaptiveSync),
    /// CTA InfoFrame Data Block, extended tag 0x20.
    InfoFrameDataBlock(CtaInfoFrameDataBlock),
    /// HDMI Forum EDID Extension Override Data Block, extended tag 0x78.
    HdmiForumEeodb(CtaHdmiForumEeodb),
    /// HDMI Forum Sink Capability Data Block, extended tag 0x79.
    HdmiForumSinkCapability(CtaHdmiForumSinkCapability),
    /// DisplayID Type VII Video Timing Data Block, extended tag 0x22.
    VtdbType7 {
        /// Decoded Type VII timing.
        timing: DisplayIdDetailedTiming,
        /// Descriptor bytes after the 20-byte Type VII timing.
        extra: Vec<u8>,
    },
    /// DisplayID Type VIII Video Timing Data Block, extended tag 0x23.
    VtdbType8(CtaVtdbType8),
    /// DisplayID Type X Video Timing Data Block, extended tag 0x2A.
    VtdbTypeX {
        /// Formula-based timing descriptors in source order.
        timings: Vec<DisplayIdTypeXTiming>,
    },
    /// HDMI Forum Source-Based Tone Mapping Data Block, extended tag 0x7A.
    HdmiForumSbtm(CtaHdmiForumSbtm),
    /// An unsupported CTA extended data block.
    Unknown {
        /// Extended tag code.
        extended_tag: u8,
        /// Payload bytes after the extended tag.
        payload: Vec<u8>,
    },
}

/// Kind of a CTA-861 data block that has a typed view.
///
/// A kind owns its raw tag rule, including the extended tag for extended data
/// blocks. Callers select a kind without knowing raw tag codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CtaDataBlockKind {
    /// Video Data Block (tag 2).
    Video,
    /// Short Audio Descriptor Data Block (tag 1).
    Audio,
    /// Speaker Allocation Data Block (tag 4).
    SpeakerAllocation,
    /// Vendor-Specific Data Block (tag 3).
    VendorSpecific,
    /// Video Capability Data Block (extended tag `0x00`).
    VideoCapability,
    /// Vendor-Specific Video Data Block (extended tag `0x01`).
    VendorSpecificVideo,
    /// Vendor-Specific Audio Data Block (extended tag `0x11`).
    VendorSpecificAudio,
    /// VESA Display Device Data Block (extended tag `0x02`).
    VesaDisplayDevice,
    /// Colorimetry Data Block (extended tag `0x05`).
    Colorimetry,
    /// HDR Static Metadata Data Block (extended tag `0x06`).
    HdrStaticMetadata,
    /// HDR Dynamic Metadata Data Block (extended tag `0x07`).
    HdrDynamicMetadata,
    /// Video Format Preference Data Block (extended tag `0x0D`).
    VideoFormatPreference,
    /// YCbCr 4:2:0 Video Data Block (extended tag `0x0E`).
    Y420Video,
    /// YCbCr 4:2:0 Capability Map Data Block (extended tag `0x0F`).
    Y420CapabilityMap,
    /// Native Video Resolution Data Block (extended tag `0x08`).
    NativeVideoResolution,
    /// HDMI Audio Data Block (extended tag `0x12`).
    HdmiAudio,
    /// Room Configuration Data Block (extended tag `0x13`).
    RoomConfiguration,
    /// Speaker Location Data Block (extended tag `0x14`).
    SpeakerLocation,
    /// Adaptive-Sync Data Block (extended tag `0x1A`).
    AdaptiveSync,
    /// InfoFrame Data Block (extended tag `0x20`).
    InfoFrameDataBlock,
    /// HDMI Forum EDID Extension Override Data Block (extended tag `0x78`).
    HdmiForumEeodb,
    /// HDMI Forum Sink Capability Data Block (extended tag `0x79`).
    HdmiForumSinkCapability,
    /// DisplayID Type VII Video Timing Data Block (extended tag `0x22`).
    VtdbType7,
    /// DisplayID Type VIII Video Timing Data Block (extended tag `0x23`).
    VtdbType8,
    /// DisplayID Type X Video Timing Data Block (extended tag `0x2A`).
    VtdbTypeX,
    /// HDMI Forum Source-Based Tone Mapping Data Block (extended tag `0x7A`).
    HdmiForumSbtm,
}

impl CtaDataBlockKind {
    fn matches_block(self, block: &CtaDataBlock) -> bool {
        match self {
            Self::Video => block.tag == 2,
            Self::Audio => block.tag == 1,
            Self::SpeakerAllocation => block.tag == 4,
            Self::VendorSpecific => block.tag == 3,
            Self::VideoCapability => matches_extended_tag(block, 0x00),
            Self::VendorSpecificVideo => matches_extended_tag(block, 0x01),
            Self::VendorSpecificAudio => matches_extended_tag(block, 0x11),
            Self::VesaDisplayDevice => matches_extended_tag(block, 0x02),
            Self::Colorimetry => matches_extended_tag(block, 0x05),
            Self::HdrStaticMetadata => matches_extended_tag(block, 0x06),
            Self::HdrDynamicMetadata => matches_extended_tag(block, 0x07),
            Self::VideoFormatPreference => matches_extended_tag(block, 0x0D),
            Self::Y420Video => matches_extended_tag(block, 0x0E),
            Self::Y420CapabilityMap => matches_extended_tag(block, 0x0F),
            Self::NativeVideoResolution => matches_extended_tag(block, 0x08),
            Self::HdmiAudio => matches_extended_tag(block, 0x12),
            Self::RoomConfiguration => matches_extended_tag(block, 0x13),
            Self::SpeakerLocation => matches_extended_tag(block, 0x14),
            Self::AdaptiveSync => matches_extended_tag(block, 0x1A),
            Self::InfoFrameDataBlock => matches_extended_tag(block, 0x20),
            Self::HdmiForumEeodb => matches_extended_tag(block, 0x78),
            Self::HdmiForumSinkCapability => matches_extended_tag(block, 0x79),
            Self::VtdbType7 => matches_extended_tag(block, 0x22),
            Self::VtdbType8 => matches_extended_tag(block, 0x23),
            Self::VtdbTypeX => matches_extended_tag(block, 0x2A),
            Self::HdmiForumSbtm => matches_extended_tag(block, 0x7A),
        }
    }
}

fn matches_extended_tag(block: &CtaDataBlock, extended_tag: u8) -> bool {
    block.tag == 7 && block.payload.first() == Some(&extended_tag)
}

/// A CTA-861 Adaptive-Sync Data Block (Extended Tag 0x1A).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaAdaptiveSync {
    /// Capability and descriptor flags (byte 1).
    pub flags: u8,
    /// Minimum supported refresh rate in Hz (byte 2).
    pub min_refresh_hz: u8,
    /// Maximum supported refresh rate in Hz (byte 3).
    pub max_refresh_hz: u8,
    /// Original extended-tag-prefixed payload (`[0x1A, ...]`).
    pub raw: Vec<u8>,
}

impl CtaAdaptiveSync {
    /// Create a new Adaptive-Sync descriptor with the specified refresh rates and flags.
    pub fn new(
        min_refresh_hz: u8,
        max_refresh_hz: u8,
        flags: u8,
    ) -> Result<Self, ExtensionWriteError> {
        if min_refresh_hz == 0 || max_refresh_hz == 0 || min_refresh_hz > max_refresh_hz {
            return Err(ExtensionWriteError::InvalidRefreshRateRange {
                min_refresh_hz,
                max_refresh_hz,
            });
        }
        let raw = vec![0x1A, flags, min_refresh_hz, max_refresh_hz];
        Ok(Self {
            flags,
            min_refresh_hz,
            max_refresh_hz,
            raw,
        })
    }
}

/// Image size carried by a CTA Native Video Resolution Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaNativeVideoResolutionImageSize {
    /// Horizontal size in whole millimetres, or in 0.1 mm units when
    /// [`CtaNativeVideoResolution::image_size_uses_millimeters`] is false.
    pub width: u16,
    /// Vertical size in whole millimetres, or in 0.1 mm units when
    /// [`CtaNativeVideoResolution::image_size_uses_millimeters`] is false.
    pub height: u16,
}

/// A CTA-861 Native Video Resolution Data Block (extended tag `0x08`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaNativeVideoResolution {
    /// Short Video Reference of the preferred native timing (byte 0).
    pub short_video_reference: u8,
    /// Flags byte (byte 1); bit 0 marks a present image size, bit 7 selects
    /// whole millimetres rather than 0.1 mm units, and other bits are preserved.
    pub flags: u8,
    /// Optional native image size (present when `flags` bit 0 is set).
    pub image_size: Option<CtaNativeVideoResolutionImageSize>,
    /// Original extended-tag-prefixed payload (`[0x08, ...]`).
    pub raw: Vec<u8>,
}

impl CtaNativeVideoResolution {
    /// Classify the Short Video Reference byte as a VIC, DTD number, or
    /// reserved value.
    #[must_use]
    pub const fn reference(&self) -> CtaVideoFormatPreferenceReference {
        CtaVideoFormatPreference::classify_svr(self.short_video_reference)
    }

    /// Return whether the optional image size is present.
    #[must_use]
    pub const fn has_image_size(&self) -> bool {
        self.image_size.is_some()
    }

    /// Return whether image-size values are in whole millimetres (bit 7) rather
    /// than 0.1 mm units.
    #[must_use]
    pub const fn image_size_uses_millimeters(&self) -> bool {
        self.flags & 0x80 != 0
    }

    /// Return the image size in tenths of a millimetre, regardless of the
    /// encoded unit.
    #[must_use]
    pub fn image_size_tenth_millimeters(&self) -> Option<(u32, u32)> {
        self.image_size.map(|size| {
            if self.image_size_uses_millimeters() {
                (u32::from(size.width) * 10, u32::from(size.height) * 10)
            } else {
                (u32::from(size.width), u32::from(size.height))
            }
        })
    }
}

/// DisplayID Type VIII enumerated timing data carried by CTA extended tag
/// `0x23`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaVtdbType8 {
    /// Timing code space in revision bits 7..6: 0 = DMT, 1 = CTA VIC,
    /// 2 = HDMI VIC, 3 = reserved.
    pub code_type: u8,
    /// Timing code width in bytes (1 or 2; revision bit 3 selects two bytes).
    pub code_size: u8,
    /// YCbCr 4:2:0 support advertised by revision bit 5.
    pub ycbcr420: bool,
    /// Timing codes in source order.
    pub codes: Vec<u16>,
}

/// General RDM support advertised by an HDMI Forum Source-Based Tone Mapping
/// Data Block (extended tag `0x7A`, header bits 6..5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaSbtmGrdmSupport {
    /// Does not support a General RDM format (code 0).
    NotSupported,
    /// Supports an SDR-range General RDM format (code 1).
    SdrRange,
    /// Supports an HDR-range General RDM format (code 2).
    HdrRange,
    /// Reserved code 3.
    Reserved,
}

impl CtaSbtmGrdmSupport {
    const fn from_bits(value: u8) -> Self {
        match value & 0x03 {
            0 => Self::NotSupported,
            1 => Self::SdrRange,
            2 => Self::HdrRange,
            _ => Self::Reserved,
        }
    }

    const fn bits(self) -> u8 {
        match self {
            Self::NotSupported => 0,
            Self::SdrRange => 1,
            Self::HdrRange => 2,
            Self::Reserved => 3,
        }
    }
}

/// HGIG D-RDM selection in an HDMI Forum Source-Based Tone Mapping Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaSbtmHgigDrdm {
    /// HGIG D-RDM is not used (code 0); explicit brightness fields follow.
    NotUsed,
    /// HGIG D-RDM with `PBnits[0] = 600 cd/m²` (code 1).
    Pbnits600,
    /// HGIG D-RDM with `PBnits[0] = 1000 cd/m²` (code 2).
    Pbnits1000,
    /// HGIG D-RDM with `PBnits[0] = 4000 cd/m²` (code 3).
    Pbnits4000,
    /// HGIG D-RDM with `PBnits[0] = 10000 cd/m²` (code 4).
    Pbnits10000,
    /// Reserved code (`5..=7`).
    Reserved(u8),
}

impl CtaSbtmHgigDrdm {
    const fn from_code(code: u8) -> Self {
        match code & 0x07 {
            0 => Self::NotUsed,
            1 => Self::Pbnits600,
            2 => Self::Pbnits1000,
            3 => Self::Pbnits4000,
            4 => Self::Pbnits10000,
            other => Self::Reserved(other),
        }
    }

    const fn code(self) -> u8 {
        match self {
            Self::NotUsed => 0,
            Self::Pbnits600 => 1,
            Self::Pbnits1000 => 2,
            Self::Pbnits4000 => 3,
            Self::Pbnits10000 => 4,
            Self::Reserved(code) => code & 0x07,
        }
    }

    /// Return whether an HGIG D-RDM value is selected (non-zero code).
    #[must_use]
    pub const fn is_active(self) -> bool {
        !matches!(self, Self::NotUsed)
    }
}

/// Gamut description in an HDMI Forum Source-Based Tone Mapping Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaSbtmGamut {
    /// Explicit chromaticities follow in the block (code 0).
    Explicit,
    /// Rec. ITU-R BT.709 (code 1).
    Bt709,
    /// SMPTE ST 2113 (code 2).
    St2113,
    /// Rec. ITU-R BT.2020 (code 3).
    Bt2020,
}

impl CtaSbtmGamut {
    const fn from_bits(value: u8) -> Self {
        match value & 0x03 {
            0 => Self::Explicit,
            1 => Self::Bt709,
            2 => Self::St2113,
            _ => Self::Bt2020,
        }
    }

    const fn bits(self) -> u8 {
        match self {
            Self::Explicit => 0,
            Self::Bt709 => 1,
            Self::St2113 => 2,
            Self::Bt2020 => 3,
        }
    }
}

/// One CIE xy chromaticity point in an SBTM explicit gamut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaSbtmChromaticityPoint {
    /// Raw little-endian x coordinate (scaled by `0.00002`).
    pub x_raw: u16,
    /// Raw little-endian y coordinate (scaled by `0.00002`).
    pub y_raw: u16,
}

impl CtaSbtmChromaticityPoint {
    /// Decoded x coordinate.
    #[must_use]
    pub fn x(&self) -> f32 {
        f32::from(self.x_raw) * 0.000_02
    }

    /// Decoded y coordinate.
    #[must_use]
    pub fn y(&self) -> f32 {
        f32::from(self.y_raw) * 0.000_02
    }
}

/// Explicit primary and white chromaticities in an SBTM D-RDM block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaSbtmChromaticities {
    /// Red primary.
    pub red: CtaSbtmChromaticityPoint,
    /// Green primary.
    pub green: CtaSbtmChromaticityPoint,
    /// Blue primary.
    pub blue: CtaSbtmChromaticityPoint,
    /// White point.
    pub white: CtaSbtmChromaticityPoint,
}

/// One SBTM tone-mapping point (P0..P3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaSbtmTonePoint {
    /// Raw percentage-of-peak-brightness byte.
    pub percentage_raw: u8,
    /// Raw peak-brightness byte (PQ value shifted left by 1).
    pub peak_brightness_raw: u8,
}

impl CtaSbtmTonePoint {
    /// Decode the percentage of peak brightness (`100 * (m/64) * 10^-e`).
    #[must_use]
    pub fn percentage(&self) -> f32 {
        100.0
            * (f32::from(self.percentage_raw >> 2) / 64.0)
            * 10f32.powi(-i32::from(self.percentage_raw & 0x03))
    }

    /// Decode the peak brightness in cd/m².
    #[must_use]
    pub fn peak_brightness_nits(&self) -> f32 {
        sbtm_pq_to_nits(f32::from(self.peak_brightness_raw) * 2.0 / 4095.0)
    }
}

/// Explicit brightness fields carried by a non-HGIG SBTM D-RDM block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaSbtmBrightness {
    /// Raw minimum-brightness byte (PQ code shifted left by 1).
    pub min_brightness_10_raw: u8,
    /// Raw peak-brightness byte (PQ code shifted left by 4).
    pub peak_brightness_100_raw: u8,
    /// Optional tone-mapping points P0..P3 in source order.
    pub tone_mapping_points: Vec<CtaSbtmTonePoint>,
}

impl CtaSbtmBrightness {
    /// Decode the minimum brightness at 10% in cd/m².
    #[must_use]
    pub fn min_brightness_10_nits(&self) -> f32 {
        sbtm_pq_to_nits(f32::from(self.min_brightness_10_raw) * 2.0 / 4095.0)
    }

    /// Decode the peak brightness at 100% in cd/m².
    #[must_use]
    pub fn peak_brightness_100_nits(&self) -> f32 {
        sbtm_pq_to_nits(f32::from(self.peak_brightness_100_raw) * 16.0 / 4095.0)
    }
}

/// D-RDM fields in an HDMI Forum Source-Based Tone Mapping Data Block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaSbtmDrdm {
    /// Whether the "Use HGIG D-RDM" flag (byte 1 bit 4) is set.
    pub use_hgig_drdm: bool,
    /// HGIG D-RDM preset selection (byte 1 bits 2..0).
    pub hgig_drdm: CtaSbtmHgigDrdm,
    /// MaxRGB flag (byte 1 bit 5).
    pub max_rgb: bool,
    /// Gamut description (byte 1 bits 7..6).
    pub gamut: CtaSbtmGamut,
    /// Explicit chromaticities; present exactly for [`CtaSbtmGamut::Explicit`].
    pub chromaticities: Option<CtaSbtmChromaticities>,
    /// Explicit brightness fields; present exactly when HGIG D-RDM is not used.
    pub brightness: Option<CtaSbtmBrightness>,
}

/// An HDMI Forum Source-Based Tone Mapping Data Block (extended tag `0x7A`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaHdmiForumSbtm {
    /// SBTM block version (header bits 3..0).
    pub version: u8,
    /// General RDM support (header bits 6..5).
    pub grdm_support: CtaSbtmGrdmSupport,
    /// Optional D-RDM fields; present when header bit 7 is set.
    pub drdm: Option<CtaSbtmDrdm>,
}

fn sbtm_pq_to_nits(pq: f32) -> f32 {
    const M1: f32 = 2610.0 / 16384.0;
    const M2: f32 = 128.0 * (2523.0 / 4096.0);
    const C1: f32 = 3424.0 / 4096.0;
    const C2: f32 = 32.0 * (2413.0 / 4096.0);
    const C3: f32 = 32.0 * (2392.0 / 4096.0);
    let e = pq.max(0.0).powf(1.0 / M2);
    let v = (e - C1).max(0.0);
    let denominator = C2 - C3 * e;
    if denominator <= 0.0 {
        return 0.0;
    }
    (v / denominator).powf(1.0 / M1) * 10_000.0
}

/// A CTA-861 Room Configuration Data Block (extended tag `0x13`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaRoomConfiguration {
    /// Block flags (byte 0): bit 7 display flag, bit 6 speaker flag, bit 5 SLD
    /// flag, and bits 4..0 speaker count minus one when bit 6 is set.
    pub flags: u8,
    /// 24-bit speaker presence mask using the Speaker Allocation Data Block
    /// bit layout.
    pub speaker_presence_mask: CtaSpeakerAllocation,
    /// Maximum X coordinate in decimetres, when present.
    pub max_x_dm: Option<u8>,
    /// Maximum Y coordinate in decimetres, when present.
    pub max_y_dm: Option<u8>,
    /// Maximum Z coordinate in decimetres, when present.
    pub max_z_dm: Option<u8>,
    /// Display X position as signed fixed-point (divide by 64 to normalize).
    pub display_x: Option<i8>,
    /// Display Y position as signed fixed-point (divide by 64 to normalize).
    pub display_y: Option<i8>,
    /// Display Z position as signed fixed-point (divide by 64 to normalize).
    pub display_z: Option<i8>,
    /// Original extended-tag-prefixed payload (`[0x13, ...]`).
    pub raw: Vec<u8>,
}

impl CtaRoomConfiguration {
    /// Return whether the display flag (bit 7) is set.
    #[must_use]
    pub const fn has_display_flag(&self) -> bool {
        self.flags & 0x80 != 0
    }

    /// Return whether the block references a Speaker Location Data Block
    /// (bit 5).
    #[must_use]
    pub const fn has_speaker_location_block(&self) -> bool {
        self.flags & 0x20 != 0
    }

    /// Return the decoded speaker count when the speaker flag (bit 6) is set.
    #[must_use]
    pub const fn speaker_count(&self) -> Option<u8> {
        if self.flags & 0x40 != 0 {
            Some((self.flags & 0x1F) + 1)
        } else {
            None
        }
    }

    /// Return the normalized display position when all three position bytes are
    /// present.
    #[must_use]
    pub fn display_position(&self) -> Option<[f32; 3]> {
        Some([
            f32::from(self.display_x?) / 64.0,
            f32::from(self.display_y?) / 64.0,
            f32::from(self.display_z?) / 64.0,
        ])
    }
}

/// Normalized coordinates of a CTA Speaker Location descriptor (each byte is
/// stored as signed fixed-point divided by 64).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaSpeakerCoordinates {
    /// Signed X coordinate encoded byte.
    pub x: i8,
    /// Signed Y coordinate encoded byte.
    pub y: i8,
    /// Signed Z coordinate encoded byte.
    pub z: i8,
}

impl CtaSpeakerCoordinates {
    /// Return the normalized `[x, y, z]` position.
    #[must_use]
    pub fn position(&self) -> [f32; 3] {
        [
            f32::from(self.x) / 64.0,
            f32::from(self.y) / 64.0,
            f32::from(self.z) / 64.0,
        ]
    }
}

/// One descriptor in a CTA-861 Speaker Location Data Block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaSpeakerLocation {
    /// Raw descriptor flags byte: bit 6 coordinate present, bit 5 active,
    /// bits 4..0 channel index.
    pub flags: u8,
    /// Raw speaker-location byte; bits 4..0 hold the location code.
    pub location: u8,
    /// Optional explicit coordinates carried by a five-byte descriptor.
    pub coordinates: Option<CtaSpeakerCoordinates>,
}

impl CtaSpeakerLocation {
    /// Channel index (bits 4..0).
    #[must_use]
    pub const fn channel_index(&self) -> u8 {
        self.flags & 0x1F
    }

    /// Whether the channel is marked active (bit 5).
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.flags & 0x20 != 0
    }

    /// Whether the coordinate-present flag (bit 6) is set.
    #[must_use]
    pub const fn coordinates_present(&self) -> bool {
        self.flags & 0x40 != 0
    }

    /// Speaker location code (bits 4..0 of the location byte).
    #[must_use]
    pub const fn location_code(&self) -> u8 {
        self.location & 0x1F
    }
}

/// A CTA-861 Speaker Location Data Block (extended tag `0x14`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaSpeakerLocationDataBlock {
    /// Speaker location descriptors in source order.
    pub entries: Vec<CtaSpeakerLocation>,
}

/// Interface type carried by a CTA VESA Display Device Data Block (byte 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaVesaDisplayInterface {
    /// Analog interface with a subtype.
    Analog(CtaVesaAnalogInterface),
    /// LVDS with the encoded lane count.
    Lvds {
        /// Encoded lane count (0..=15).
        lanes: u8,
    },
    /// RSDS with the encoded lane count.
    Rsds {
        /// Encoded lane count (0..=15).
        lanes: u8,
    },
    /// DVI-D with the encoded channel count.
    DviD {
        /// Encoded channel count (0..=15).
        channels: u8,
    },
    /// DVI-I analog.
    DviIAnalog,
    /// DVI-I digital with the encoded channel count.
    DviIDigital {
        /// Encoded channel count (0..=15).
        channels: u8,
    },
    /// HDMI-A.
    HdmiA,
    /// HDMI-B.
    HdmiB,
    /// MDDI with the encoded channel count.
    Mddi {
        /// Encoded channel count (0..=15).
        channels: u8,
    },
    /// DisplayPort with the encoded channel count.
    DisplayPort {
        /// Encoded channel count (0..=15).
        channels: u8,
    },
    /// IEEE-1394.
    Ieee1394,
    /// M1 analog.
    M1Analog,
    /// M1 digital with the encoded channel count.
    M1Digital {
        /// Encoded channel count (0..=15).
        channels: u8,
    },
    /// Reserved interface code and low nibble.
    Reserved {
        /// High-nibble interface code (13..=15).
        code: u8,
        /// Low-nibble detail value.
        detail: u8,
    },
}

impl CtaVesaDisplayInterface {
    const fn decode(byte: u8) -> Self {
        let code = byte >> 4;
        let detail = byte & 0x0F;
        match code {
            0 => Self::Analog(match detail {
                0 => CtaVesaAnalogInterface::Vga15Hd,
                1 => CtaVesaAnalogInterface::NaviV,
                2 => CtaVesaAnalogInterface::NaviD,
                other => CtaVesaAnalogInterface::Reserved(other),
            }),
            1 => Self::Lvds { lanes: detail },
            2 => Self::Rsds { lanes: detail },
            3 => Self::DviD { channels: detail },
            4 => Self::DviIAnalog,
            5 => Self::DviIDigital { channels: detail },
            6 => Self::HdmiA,
            7 => Self::HdmiB,
            8 => Self::Mddi { channels: detail },
            9 => Self::DisplayPort { channels: detail },
            10 => Self::Ieee1394,
            11 => Self::M1Analog,
            12 => Self::M1Digital { channels: detail },
            _ => Self::Reserved { code, detail },
        }
    }

    const fn encode(self) -> u8 {
        match self {
            Self::Analog(subtype) => match subtype {
                CtaVesaAnalogInterface::Vga15Hd => 0,
                CtaVesaAnalogInterface::NaviV => 1,
                CtaVesaAnalogInterface::NaviD => 2,
                CtaVesaAnalogInterface::Reserved(value) => value & 0x0F,
            },
            Self::Lvds { lanes } => 0x10 | (lanes & 0x0F),
            Self::Rsds { lanes } => 0x20 | (lanes & 0x0F),
            Self::DviD { channels } => 0x30 | (channels & 0x0F),
            Self::DviIAnalog => 0x40,
            Self::DviIDigital { channels } => 0x50 | (channels & 0x0F),
            Self::HdmiA => 0x60,
            Self::HdmiB => 0x70,
            Self::Mddi { channels } => 0x80 | (channels & 0x0F),
            Self::DisplayPort { channels } => 0x90 | (channels & 0x0F),
            Self::Ieee1394 => 0xA0,
            Self::M1Analog => 0xB0,
            Self::M1Digital { channels } => 0xC0 | (channels & 0x0F),
            Self::Reserved { code, detail } => ((code & 0x0F) << 4) | (detail & 0x0F),
        }
    }

    fn validate_for_encoding(self) -> Result<(), ExtensionWriteError> {
        let check_nibble = |field: &'static str, value: u8| {
            if value > 0x0F {
                Err(ExtensionWriteError::InvalidCtaField {
                    field,
                    value,
                    maximum: 0x0F,
                })
            } else {
                Ok(())
            }
        };
        match self {
            Self::Analog(CtaVesaAnalogInterface::Reserved(value)) => {
                check_nibble("interface_detail", value)
            }
            Self::Lvds { lanes } | Self::Rsds { lanes } => check_nibble("interface_lanes", lanes),
            Self::DviD { channels }
            | Self::DviIDigital { channels }
            | Self::Mddi { channels }
            | Self::DisplayPort { channels }
            | Self::M1Digital { channels } => check_nibble("interface_channels", channels),
            Self::Reserved { code, detail } => {
                check_nibble("interface_code", code)?;
                check_nibble("interface_detail", detail)
            }
            _ => Ok(()),
        }
    }
}

/// Analog interface subtype in a CTA VESA Display Device Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaVesaAnalogInterface {
    /// 15HD/VGA.
    Vga15Hd,
    /// VESA NAVI-V (15HD).
    NaviV,
    /// VESA NAVI-D.
    NaviD,
    /// Reserved subtype.
    Reserved(u8),
}

/// Content protection support in a CTA VESA Display Device Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaVesaContentProtection {
    /// No content protection (code 0).
    None,
    /// HDCP (code 1).
    Hdcp,
    /// DTCP (code 2).
    Dtcp,
    /// DPCP (code 3).
    Dpcp,
    /// Reserved byte value.
    Reserved(u8),
}

impl CtaVesaContentProtection {
    const fn from_byte(byte: u8) -> Self {
        match byte {
            0 => Self::None,
            1 => Self::Hdcp,
            2 => Self::Dtcp,
            3 => Self::Dpcp,
            other => Self::Reserved(other),
        }
    }

    const fn to_byte(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Hdcp => 1,
            Self::Dtcp => 2,
            Self::Dpcp => 3,
            Self::Reserved(value) => value,
        }
    }
}

/// Default orientation code in a CTA VESA Display Device Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaVesaDefaultOrientation {
    /// Landscape.
    Landscape,
    /// Portrait.
    Portrait,
    /// Not fixed.
    NotFixed,
    /// Undefined.
    Undefined,
}

/// Rotation capability code in a CTA VESA Display Device Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaVesaRotationCapability {
    /// No rotation.
    None,
    /// 90 degrees clockwise.
    Clockwise90,
    /// 90 degrees counterclockwise.
    CounterClockwise90,
    /// Either direction.
    EitherDirection,
}

/// Zero-pixel location code in a CTA VESA Display Device Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaVesaZeroPixelLocation {
    /// Upper left.
    UpperLeft,
    /// Upper right.
    UpperRight,
    /// Lower left.
    LowerLeft,
    /// Lower right.
    LowerRight,
}

/// Scan direction code in a CTA VESA Display Device Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaVesaScanDirection {
    /// Not defined.
    NotDefined,
    /// Fast scan on the major (long) axis.
    MajorAxisFast,
    /// Fast scan on the minor (short) axis.
    MinorAxisFast,
    /// Reserved value 3.
    Reserved,
}

/// Sub-pixel layout code in a CTA VESA Display Device Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaVesaSubpixelLayout {
    /// Not defined.
    NotDefined,
    /// RGB vertical stripes.
    RgbVerticalStripes,
    /// RGB horizontal stripes.
    RgbHorizontalStripes,
    /// Vertical stripes using primary order.
    VerticalStripesPrimaryOrder,
    /// Horizontal stripes using primary order.
    HorizontalStripesPrimaryOrder,
    /// Quad sub-pixels with red at top left.
    QuadRedTopLeft,
    /// Quad sub-pixels with red at bottom left.
    QuadRedBottomLeft,
    /// Delta (triad) RGB sub-pixels.
    DeltaRgbTriad,
    /// Mosaic.
    Mosaic,
    /// Quad sub-pixels, RGB plus one additional color.
    QuadRgbPlusOne,
    /// Five sub-pixels, RGB plus two additional colors.
    FiveSubpixelsRgbPlusTwo,
    /// Six sub-pixels, RGB plus three additional colors.
    SixSubpixelsRgbPlusThree,
    /// Clairvoyante PenTile matrix layout.
    ClairvoyantePentile,
    /// Reserved layout byte.
    Reserved(u8),
}

impl CtaVesaSubpixelLayout {
    const fn from_byte(byte: u8) -> Self {
        match byte {
            0 => Self::NotDefined,
            1 => Self::RgbVerticalStripes,
            2 => Self::RgbHorizontalStripes,
            3 => Self::VerticalStripesPrimaryOrder,
            4 => Self::HorizontalStripesPrimaryOrder,
            5 => Self::QuadRedTopLeft,
            6 => Self::QuadRedBottomLeft,
            7 => Self::DeltaRgbTriad,
            8 => Self::Mosaic,
            9 => Self::QuadRgbPlusOne,
            10 => Self::FiveSubpixelsRgbPlusTwo,
            11 => Self::SixSubpixelsRgbPlusThree,
            12 => Self::ClairvoyantePentile,
            other => Self::Reserved(other),
        }
    }

    const fn to_byte(self) -> u8 {
        match self {
            Self::NotDefined => 0,
            Self::RgbVerticalStripes => 1,
            Self::RgbHorizontalStripes => 2,
            Self::VerticalStripesPrimaryOrder => 3,
            Self::HorizontalStripesPrimaryOrder => 4,
            Self::QuadRedTopLeft => 5,
            Self::QuadRedBottomLeft => 6,
            Self::DeltaRgbTriad => 7,
            Self::Mosaic => 8,
            Self::QuadRgbPlusOne => 9,
            Self::FiveSubpixelsRgbPlusTwo => 10,
            Self::SixSubpixelsRgbPlusThree => 11,
            Self::ClairvoyantePentile => 12,
            Self::Reserved(value) => value,
        }
    }
}

/// Dithering mode in a CTA VESA Display Device Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaVesaDithering {
    /// None.
    None,
    /// Spatial.
    Spatial,
    /// Temporal.
    Temporal,
    /// Spatial and temporal.
    SpatialAndTemporal,
}

/// Frame-rate conversion mode in a CTA VESA Display Device Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CtaVesaFrameRateConversion {
    /// None.
    None,
    /// Single buffering.
    SingleBuffering,
    /// Double buffering.
    DoubleBuffering,
    /// Advanced frame rate conversion.
    Advanced,
}

/// One additional primary chromaticity in a CTA VESA Display Device Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaVesaChromaticity {
    /// Raw 10-bit x coordinate (decoded value is `x_raw / 1024`).
    pub x_raw: u16,
    /// Raw 10-bit y coordinate (decoded value is `y_raw / 1024`).
    pub y_raw: u16,
}

impl CtaVesaChromaticity {
    /// Decode the x chromaticity coordinate.
    #[must_use]
    pub fn x(&self) -> f32 {
        f32::from(self.x_raw) / 1024.0
    }

    /// Decode the y chromaticity coordinate.
    #[must_use]
    pub fn y(&self) -> f32 {
        f32::from(self.y_raw) / 1024.0
    }
}

/// A CTA-861 VESA Display Device Data Block (extended tag `0x02`, 30-byte
/// payload after the extended tag).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaVesaDisplayDevice {
    /// Interface type (byte 0).
    pub interface: CtaVesaDisplayInterface,
    /// Interface standard version major nibble (byte 1 high nibble).
    pub interface_version_major: u8,
    /// Interface standard version minor nibble (byte 1 low nibble).
    pub interface_version_minor: u8,
    /// Content protection support (byte 2).
    pub content_protection: CtaVesaContentProtection,
    /// Minimum clock frequency in MHz (byte 3 bits 7..2).
    pub min_clock_mhz: u8,
    /// Maximum clock frequency in MHz (byte 3 bits 1..0 and byte 4).
    pub max_clock_mhz: u16,
    /// Device native pixel width (bytes 5..=6).
    pub native_width: u16,
    /// Device native pixel height (bytes 7..=8).
    pub native_height: u16,
    /// Aspect ratio byte (decoded ratio is `(100 + value) / 100`).
    pub aspect_ratio_raw: u8,
    /// Default orientation (byte 10 bits 7..6).
    pub default_orientation: CtaVesaDefaultOrientation,
    /// Rotation capability (byte 10 bits 5..4).
    pub rotation_capability: CtaVesaRotationCapability,
    /// Zero-pixel location (byte 10 bits 3..2).
    pub zero_pixel_location: CtaVesaZeroPixelLocation,
    /// Scan direction (byte 10 bits 1..0).
    pub scan_direction: CtaVesaScanDirection,
    /// Sub-pixel layout (byte 11).
    pub subpixel_layout: CtaVesaSubpixelLayout,
    /// Horizontal dot/pixel pitch in hundredths of a millimetre (byte 12).
    pub horizontal_pitch_hundredths_mm: u8,
    /// Vertical dot/pixel pitch in hundredths of a millimetre (byte 13).
    pub vertical_pitch_hundredths_mm: u8,
    /// Dithering mode (byte 14 bits 7..6).
    pub dithering: CtaVesaDithering,
    /// Direct drive flag (byte 14 bit 5).
    pub direct_drive: bool,
    /// Overdrive not recommended flag (byte 14 bit 4).
    pub overdrive_not_recommended: bool,
    /// Deinterlacing support flag (byte 14 bit 3).
    pub deinterlacing: bool,
    /// Audio support flag (byte 15 bit 7).
    pub audio_support: bool,
    /// Separate audio inputs provided flag (byte 15 bit 6).
    pub separate_audio_inputs: bool,
    /// Audio input override flag (byte 15 bit 5).
    pub audio_input_override: bool,
    /// Raw audio delay byte (byte 16); use
    /// [`Self::audio_delay_ms`] for the signed two-millisecond decoding.
    pub audio_delay_raw: u8,
    /// Frame-rate conversion mode (byte 17 bits 7..6).
    pub frame_rate_conversion: CtaVesaFrameRateConversion,
    /// Frame-rate deviation in frames per second (byte 17 bits 5..0).
    pub frame_rate_deviation_fps: u8,
    /// Nominal frame rate in frames per second (byte 18).
    pub nominal_frame_rate_fps: u8,
    /// Interface color bit depth in bits per channel (byte 19 high nibble + 1).
    pub interface_color_depth_bpc: u8,
    /// Display color bit depth in bits per channel (byte 19 low nibble + 1).
    pub display_color_depth_bpc: u8,
    /// Additional primary chromaticities (up to three, bytes 20..=27).
    pub additional_primaries: Vec<CtaVesaChromaticity>,
    /// Response time in milliseconds (byte 28 bits 6..0).
    pub response_time_ms: u8,
    /// Whether the response time is white-to-black (byte 28 bit 7).
    pub response_time_white_to_black: bool,
    /// Horizontal overscan percentage (byte 29 high nibble).
    pub horizontal_overscan_percent: u8,
    /// Vertical overscan percentage (byte 29 low nibble).
    pub vertical_overscan_percent: u8,
}

impl CtaVesaDisplayDevice {
    /// Decode the raw audio delay byte into signed milliseconds, where `None`
    /// means the byte is zero (no delay information).
    #[must_use]
    pub const fn audio_delay_ms(&self) -> Option<i16> {
        if self.audio_delay_raw == 0 {
            None
        } else if self.audio_delay_raw & 0x80 != 0 {
            Some((self.audio_delay_raw as i16 & 0x7F) * 2)
        } else {
            Some(-((self.audio_delay_raw as i16 & 0x7F) * 2))
        }
    }

    /// Return the decoded aspect ratio (`(100 + raw) / 100`).
    #[must_use]
    pub fn aspect_ratio(&self) -> f32 {
        (f32::from(self.aspect_ratio_raw) + 100.0) / 100.0
    }
}

/// Resolved CTA-861 YCbCr 4:2:0 video capabilities for a CTA data collection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaY420Support {
    /// Video modes from regular Video Data Blocks that also support YCbCr 4:2:0 (via Capability Map).
    pub capability_map_modes: Vec<CtaVideoMode>,
    /// Video modes that only support YCbCr 4:2:0 (from Y420 Video Data Blocks).
    pub only_420_modes: Vec<CtaVideoMode>,
}

impl CtaY420Support {
    /// Resolve YCbCr 4:2:0 video capabilities across a collection of CTA data blocks.
    pub fn resolve_from_blocks(blocks: &[CtaDataBlock]) -> Result<Self, ExtensionError> {
        let mut standard_svds = Vec::new();
        let mut only_420_modes = Vec::new();
        let mut capability_maps = Vec::new();

        for block in blocks {
            match block.view()? {
                CtaDataBlockView::Video { modes } => {
                    standard_svds.extend(modes);
                }
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::Y420Video { modes }) => {
                    only_420_modes.extend(modes);
                }
                CtaDataBlockView::Extended(CtaExtendedDataBlockView::Y420CapabilityMap { raw }) => {
                    capability_maps.push(raw);
                }
                _ => {}
            }
        }

        let mut capability_map_modes = Vec::new();
        if !capability_maps.is_empty() {
            if standard_svds.is_empty() {
                return Err(ExtensionError::Y420CapabilityMapMissingVideoDataBlock);
            }
            for raw in &capability_maps {
                if raw.len() <= 1 {
                    for &mode in &standard_svds {
                        if !capability_map_modes.contains(&mode) {
                            capability_map_modes.push(mode);
                        }
                    }
                } else {
                    for (byte_offset, &byte) in raw[1..].iter().enumerate() {
                        for bit in 0..8 {
                            if (byte & (1 << bit)) != 0 {
                                let svd_index = byte_offset * 8 + bit;
                                if svd_index >= standard_svds.len() {
                                    return Err(ExtensionError::Y420CapabilityMapIndexOutOfRange {
                                        index: svd_index,
                                        available_svds: standard_svds.len(),
                                    });
                                }
                                let mode = standard_svds[svd_index];
                                if !capability_map_modes.contains(&mode) {
                                    capability_map_modes.push(mode);
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(Self {
            capability_map_modes,
            only_420_modes,
        })
    }

    /// Returns all VICs supporting YCbCr 4:2:0 without duplicates.
    #[must_use]
    pub fn all_420_vics(&self) -> Vec<u8> {
        let mut vics = Vec::new();
        for mode in self.capability_map_modes.iter().chain(&self.only_420_modes) {
            if !vics.contains(&mode.vic) {
                vics.push(mode.vic);
            }
        }
        vics
    }

    /// Returns whether the specified VIC supports YCbCr 4:2:0.
    #[must_use]
    pub fn supports_vic(&self, vic: u8) -> bool {
        self.capability_map_modes.iter().any(|m| m.vic == vic)
            || self.only_420_modes.iter().any(|m| m.vic == vic)
    }

    /// Returns whether the specified VIC is 4:2:0-only.
    #[must_use]
    pub fn is_420_only(&self, vic: u8) -> bool {
        self.only_420_modes.iter().any(|m| m.vic == vic)
            && !self.capability_map_modes.iter().any(|m| m.vic == vic)
    }
}
fn vendor_payload_template(
    raw: &[u8],
    expected_oui: [u8; 3],
) -> Result<Vec<u8>, ExtensionWriteError> {
    if raw.len() < 3 {
        return Err(ExtensionWriteError::CtaPayloadTooShort {
            tag: 3,
            length: raw.len(),
            minimum: 3,
        });
    }
    let actual_oui = [raw[0], raw[1], raw[2]];
    if actual_oui != expected_oui {
        return Err(ExtensionWriteError::InvalidCtaVendorOui {
            expected: expected_oui,
            actual: actual_oui,
        });
    }
    Ok(raw.to_vec())
}

fn write_vendor_byte(
    payload: &mut [u8],
    raw: &[u8],
    offset: usize,
    value: u8,
    default: u8,
) -> Result<(), ExtensionWriteError> {
    if raw.get(offset).copied().unwrap_or(default) != value {
        if raw.len() <= offset {
            return Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 3,
                length: raw.len(),
                minimum: offset + 1,
            });
        }
        payload[offset] = value;
    }
    Ok(())
}

fn write_vendor_optional_byte(
    payload: &mut [u8],
    raw: &[u8],
    offset: usize,
    value: Option<u8>,
    field: &'static str,
) -> Result<(), ExtensionWriteError> {
    if value.is_none() && raw.get(offset).is_some() {
        return Err(ExtensionWriteError::InvalidCtaVendorField { field });
    }
    if raw.get(offset).copied() != value {
        if raw.len() <= offset {
            return Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 3,
                length: raw.len(),
                minimum: offset + 1,
            });
        }
        payload[offset] = value.expect("a present value was checked above");
    }
    Ok(())
}

fn write_vendor_rate(
    payload: &mut [u8],
    raw: &[u8],
    offset: usize,
    value: Option<u16>,
    field: &'static str,
) -> Result<(), ExtensionWriteError> {
    let encoded = match value {
        None => 0,
        Some(rate) if rate != 0 && rate % 5 == 0 && rate / 5 <= u16::from(u8::MAX) => {
            (rate / 5) as u8
        }
        Some(rate) => {
            return Err(ExtensionWriteError::InvalidCtaVendorRate { field, value: rate });
        }
    };
    let decoded = raw
        .get(offset)
        .copied()
        .filter(|&byte| byte != 0)
        .map(|byte| u16::from(byte) * 5);
    if value != decoded {
        if raw.len() <= offset {
            return Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 3,
                length: raw.len(),
                minimum: offset + 1,
            });
        }
        payload[offset] = encoded;
    }
    Ok(())
}

const CTA_EXT_VENDOR_SPECIFIC_VIDEO: u8 = 0x01;
const CTA_EXT_VENDOR_SPECIFIC_AUDIO: u8 = 0x11;
const CTA_EXT_INFO_FRAME_DATA_BLOCK: u8 = 0x20;
const CTA_EXT_HDMI_FORUM_EEODB: u8 = 0x78;
const CTA_EXT_HDMI_FORUM_SCDB: u8 = 0x79;
const CTA_EXT_NATIVE_VIDEO_RESOLUTION: u8 = 0x08;
const CTA_EXT_VESA_DISPLAY_DEVICE: u8 = 0x02;
const CTA_EXT_VTDB_TYPE_8: u8 = 0x23;
const CTA_EXT_ROOM_CONFIGURATION: u8 = 0x13;
const CTA_EXT_SPEAKER_LOCATION: u8 = 0x14;
const CTA_EXT_HDMI_FORUM_SBTM: u8 = 0x7A;
const DOLBY_OUI: [u8; 3] = [0x46, 0xD0, 0x00];
const HDR10_PLUS_OUI: [u8; 3] = [0x8B, 0x84, 0x90];

fn vendor_specific_video_payload_template(
    raw: &[u8],
    expected_oui: [u8; 3],
    minimum_payload: usize,
) -> Result<Vec<u8>, ExtensionWriteError> {
    if raw.first().copied() != Some(CTA_EXT_VENDOR_SPECIFIC_VIDEO) {
        return Err(ExtensionWriteError::InvalidCtaExtendedPayload {
            expected_tag: CTA_EXT_VENDOR_SPECIFIC_VIDEO,
            actual_tag: raw.first().copied(),
            length: raw.len(),
        });
    }
    if raw.len() < 4 {
        return Err(ExtensionWriteError::CtaPayloadTooShort {
            tag: 7,
            length: raw.len(),
            minimum: 4,
        });
    }
    let actual_oui = [raw[1], raw[2], raw[3]];
    if actual_oui != expected_oui {
        return Err(ExtensionWriteError::InvalidCtaVendorOui {
            expected: expected_oui,
            actual: actual_oui,
        });
    }
    if raw.len() < minimum_payload {
        return Err(ExtensionWriteError::CtaPayloadTooShort {
            tag: 7,
            length: raw.len(),
            minimum: minimum_payload,
        });
    }
    Ok(raw.to_vec())
}

fn vendor_specific_audio_payload_template(
    raw: &[u8],
    expected_oui: [u8; 3],
    minimum_payload: usize,
) -> Result<Vec<u8>, ExtensionWriteError> {
    if raw.first().copied() != Some(CTA_EXT_VENDOR_SPECIFIC_AUDIO) {
        return Err(ExtensionWriteError::InvalidCtaExtendedPayload {
            expected_tag: CTA_EXT_VENDOR_SPECIFIC_AUDIO,
            actual_tag: raw.first().copied(),
            length: raw.len(),
        });
    }
    if raw.len() < 4 {
        return Err(ExtensionWriteError::CtaPayloadTooShort {
            tag: 7,
            length: raw.len(),
            minimum: 4,
        });
    }
    let actual_oui = [raw[1], raw[2], raw[3]];
    if actual_oui != expected_oui {
        return Err(ExtensionWriteError::InvalidCtaVendorOui {
            expected: expected_oui,
            actual: actual_oui,
        });
    }
    if raw.len() < minimum_payload {
        return Err(ExtensionWriteError::CtaPayloadTooShort {
            tag: 7,
            length: raw.len(),
            minimum: minimum_payload,
        });
    }
    Ok(raw.to_vec())
}

fn decode_hdmi_audio(payload: &[u8]) -> Result<CtaHdmiAudio, ExtensionError> {
    const EXTENDED_TAG: u8 = 0x12;
    if payload.len() < 3 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: EXTENDED_TAG,
            length: payload.len(),
            minimum: 3,
        });
    }
    let flags = payload[1];
    let max_streams = (flags & 0x03) + 1;
    let ms_non_mixed = flags & 0x04 != 0;
    let descriptor_count = usize::from(payload[2] & 0x07);
    let speaker_bytes = if descriptor_count > 0 { 4 } else { 0 };
    let minimum = 3 + descriptor_count * 4 + speaker_bytes;
    if payload.len() < minimum {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: EXTENDED_TAG,
            length: payload.len(),
            minimum,
        });
    }
    let mut descriptors_3d = Vec::with_capacity(descriptor_count);
    for index in 0..descriptor_count {
        let offset = 3 + index * 4;
        descriptors_3d.push(CtaAudioDescriptor {
            format: payload[offset] & 0x0F,
            channels: (payload[offset + 1] & 0x1F) + 1,
            sample_rates: payload[offset + 2] & 0x7F,
            format_specific: payload[offset + 3],
        });
    }
    let speaker_allocation_3d = if descriptor_count > 0 {
        let offset = 3 + descriptor_count * 4;
        Some(CtaHdmiAudio3dSpeakerAllocation {
            speakers: CtaSpeakerAllocation {
                raw_mask: [payload[offset], payload[offset + 1], payload[offset + 2]],
            },
            layout: CtaHdmiAudio3dLayout::from_code(payload[offset + 3] >> 4),
        })
    } else {
        None
    };
    Ok(CtaHdmiAudio {
        max_streams,
        ms_non_mixed,
        descriptors_3d,
        speaker_allocation_3d,
        raw: payload.to_vec(),
    })
}

fn decode_dolby_audio(payload: &[u8]) -> Result<CtaDolbyAudio, ExtensionError> {
    if payload.len() < 6 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_VENDOR_SPECIFIC_AUDIO,
            length: payload.len(),
            minimum: 6,
        });
    }
    let flags = payload[4];
    Ok(CtaDolbyAudio {
        version: 1 + (flags & 0x07),
        headphone_playback_only: flags & 0x80 != 0,
        height_speaker_zone_present: flags & 0x40 != 0,
        surround_speaker_zone_present: flags & 0x20 != 0,
        center_speaker_zone_present: flags & 0x10 != 0,
        mat_pcm_48khz_only: payload[5] & 0x01 != 0,
        raw: payload.to_vec(),
    })
}

fn decode_info_frame_data_block(payload: &[u8]) -> Result<CtaInfoFrameDataBlock, ExtensionError> {
    if payload.len() < 3 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_INFO_FRAME_DATA_BLOCK,
            length: payload.len(),
            minimum: 3,
        });
    }
    let header_length = usize::from(payload[1] >> 5);
    let entries_offset = 3 + header_length;
    if payload.len() < entries_offset {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_INFO_FRAME_DATA_BLOCK,
            length: payload.len(),
            minimum: entries_offset,
        });
    }
    let mut entries = Vec::new();
    let mut offset = entries_offset;
    while offset < payload.len() {
        let byte = payload[offset];
        if byte >> 5 != 0 {
            return Err(ExtensionError::InvalidCtaInfoFrameEntry {
                offset,
                reason: "entry payload-size bits are not zero",
            });
        }
        let info_frame_type = byte & 0x1F;
        let entry_len = if info_frame_type == 1 { 4 } else { 1 };
        if payload.len() - offset < entry_len {
            return Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: CTA_EXT_INFO_FRAME_DATA_BLOCK,
                length: payload.len(),
                minimum: offset + entry_len,
            });
        }
        let raw = payload[offset..offset + entry_len].to_vec();
        let oui = (info_frame_type == 1).then(|| {
            [
                payload[offset + 1],
                payload[offset + 2],
                payload[offset + 3],
            ]
        });
        entries.push(CtaInfoFrameEntry {
            info_frame_type,
            oui,
            raw,
        });
        offset += entry_len;
    }
    Ok(CtaInfoFrameDataBlock {
        vsif_count: payload[2],
        header: payload[3..entries_offset].to_vec(),
        entries,
        raw: payload.to_vec(),
    })
}

fn decode_hdmi_forum_sink_capability(
    payload: &[u8],
) -> Result<CtaHdmiForumSinkCapability, ExtensionError> {
    if payload.len() < 7 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_HDMI_FORUM_SCDB,
            length: payload.len(),
            minimum: 7,
        });
    }
    let body = &payload[3..];
    let max_tmds_character_rate_mhz = (body[1] != 0).then(|| u16::from(body[1]) * 5);
    let vrr_min_hz = body.get(5).map(|&byte| byte & 0x3F).filter(|&hz| hz != 0);
    let vrr_max_hz = if body.len() >= 7 {
        let b5 = body[5];
        let max = (u16::from(b5 & 0xC0) << 2) | u16::from(body[6]);
        (max != 0).then_some(max)
    } else {
        None
    };
    Ok(CtaHdmiForumSinkCapability {
        version: body[0],
        max_tmds_character_rate_mhz,
        scdc_flags: body[2],
        max_frl_rate: Some(body[3] >> 4),
        deep_color_420_flags: body[3] & 0x0F,
        vrr_flags: body.get(4).copied(),
        vrr_min_hz,
        vrr_max_hz,
        dsc_flags: body.get(7).copied(),
        dsc_max_slices: body.get(8).copied(),
        dsc_total_chunk_kbytes: body.get(9).copied(),
        raw: payload.to_vec(),
    })
}

fn decode_native_video_resolution(
    payload: &[u8],
) -> Result<CtaNativeVideoResolution, ExtensionError> {
    if payload.len() < 2 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_NATIVE_VIDEO_RESOLUTION,
            length: payload.len(),
            minimum: 2,
        });
    }
    let flags = payload.get(2).copied().unwrap_or(0);
    let image_size = if flags & 0x01 != 0 {
        if payload.len() < 7 {
            return Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: CTA_EXT_NATIVE_VIDEO_RESOLUTION,
                length: payload.len(),
                minimum: 7,
            });
        }
        Some(CtaNativeVideoResolutionImageSize {
            width: u16::from_le_bytes([payload[3], payload[4]]),
            height: u16::from_le_bytes([payload[5], payload[6]]),
        })
    } else {
        None
    };
    Ok(CtaNativeVideoResolution {
        short_video_reference: payload[1],
        flags,
        image_size,
        raw: payload.to_vec(),
    })
}

fn decode_vtdb_type8(payload: &[u8]) -> Result<CtaVtdbType8, ExtensionError> {
    if payload.len() < 3 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_VTDB_TYPE_8,
            length: payload.len(),
            minimum: 3,
        });
    }
    let revision = payload[1];
    let code_type = revision >> 6;
    let ycbcr420 = revision & 0x20 != 0;
    let code_size = if revision & 0x08 != 0 { 2u8 } else { 1u8 };
    let code_bytes = &payload[2..];
    let width = usize::from(code_size);
    if code_bytes.is_empty() || !code_bytes.len().is_multiple_of(width) {
        return Err(ExtensionError::InvalidCtaVtdbLength {
            extended_tag: CTA_EXT_VTDB_TYPE_8,
            length: payload.len(),
            reason: "Type VIII timing-code bytes do not match the declared code width",
        });
    }
    let codes = code_bytes
        .chunks_exact(width)
        .map(|chunk| {
            if width == 1 {
                u16::from(chunk[0])
            } else {
                u16::from_le_bytes([chunk[0], chunk[1]])
            }
        })
        .collect();
    Ok(CtaVtdbType8 {
        code_type,
        code_size,
        ycbcr420,
        codes,
    })
}

fn decode_sbtm_chromaticity(bytes: &[u8]) -> CtaSbtmChromaticityPoint {
    CtaSbtmChromaticityPoint {
        x_raw: u16::from_le_bytes([bytes[0], bytes[1]]),
        y_raw: u16::from_le_bytes([bytes[2], bytes[3]]),
    }
}

fn decode_hdmi_forum_sbtm(payload: &[u8]) -> Result<CtaHdmiForumSbtm, ExtensionError> {
    let body = &payload[1..];
    if body.is_empty() {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_HDMI_FORUM_SBTM,
            length: payload.len(),
            minimum: 2,
        });
    }
    let header = body[0];
    let version = header & 0x0F;
    let grdm_support = CtaSbtmGrdmSupport::from_bits((header >> 5) & 0x03);
    if header & 0x80 == 0 {
        if body.len() != 1 {
            return Err(ExtensionError::InvalidCtaSbtmLayout {
                reason: "trailing bytes without a D-RDM section",
            });
        }
        return Ok(CtaHdmiForumSbtm {
            version,
            grdm_support,
            drdm: None,
        });
    }
    if body.len() < 2 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_HDMI_FORUM_SBTM,
            length: payload.len(),
            minimum: 3,
        });
    }
    let flags = body[1];
    let use_hgig_drdm = flags & 0x10 != 0;
    let hgig_drdm = CtaSbtmHgigDrdm::from_code(flags & 0x07);
    let max_rgb = flags & 0x20 != 0;
    let gamut = CtaSbtmGamut::from_bits(flags >> 6);
    let mut offset = 2usize;
    let chromaticities = if matches!(gamut, CtaSbtmGamut::Explicit) {
        if body.len() < offset + 16 {
            return Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: CTA_EXT_HDMI_FORUM_SBTM,
                length: payload.len(),
                minimum: 1 + offset + 16,
            });
        }
        let point = |index: usize| {
            decode_sbtm_chromaticity(&body[offset + index * 4..offset + index * 4 + 4])
        };
        let points = CtaSbtmChromaticities {
            red: point(0),
            green: point(1),
            blue: point(2),
            white: point(3),
        };
        offset += 16;
        Some(points)
    } else {
        None
    };
    let brightness = if hgig_drdm.is_active() {
        if offset != body.len() {
            return Err(ExtensionError::InvalidCtaSbtmLayout {
                reason: "trailing bytes after an active HGIG D-RDM selection",
            });
        }
        None
    } else {
        if body.len() < offset + 2 {
            return Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: CTA_EXT_HDMI_FORUM_SBTM,
                length: payload.len(),
                minimum: 1 + offset + 2,
            });
        }
        let min_brightness_10_raw = body[offset];
        let peak_brightness_100_raw = body[offset + 1];
        offset += 2;
        let mut tone_mapping_points = Vec::new();
        while offset < body.len() {
            if body.len() - offset < 2 {
                return Err(ExtensionError::InvalidCtaSbtmLayout {
                    reason: "incomplete tone-mapping point",
                });
            }
            if tone_mapping_points.len() == 4 {
                return Err(ExtensionError::InvalidCtaSbtmLayout {
                    reason: "more than four tone-mapping points",
                });
            }
            tone_mapping_points.push(CtaSbtmTonePoint {
                percentage_raw: body[offset],
                peak_brightness_raw: body[offset + 1],
            });
            offset += 2;
        }
        Some(CtaSbtmBrightness {
            min_brightness_10_raw,
            peak_brightness_100_raw,
            tone_mapping_points,
        })
    };
    Ok(CtaHdmiForumSbtm {
        version,
        grdm_support,
        drdm: Some(CtaSbtmDrdm {
            use_hgig_drdm,
            hgig_drdm,
            max_rgb,
            gamut,
            chromaticities,
            brightness,
        }),
    })
}

fn decode_room_configuration(payload: &[u8]) -> Result<CtaRoomConfiguration, ExtensionError> {
    if payload.len() < 5 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_ROOM_CONFIGURATION,
            length: payload.len(),
            minimum: 5,
        });
    }
    let body = &payload[1..];
    let flags = body[0];
    let speaker_presence_mask = CtaSpeakerAllocation {
        raw_mask: [body[1], body[2], body[3]],
    };
    let (max_x_dm, max_y_dm, max_z_dm) = if body.len() >= 7 {
        (Some(body[4]), Some(body[5]), Some(body[6]))
    } else {
        (None, None, None)
    };
    let (display_x, display_y, display_z) = if body.len() >= 10 {
        (
            Some(body[7] as i8),
            Some(body[8] as i8),
            Some(body[9] as i8),
        )
    } else {
        (None, None, None)
    };
    Ok(CtaRoomConfiguration {
        flags,
        speaker_presence_mask,
        max_x_dm,
        max_y_dm,
        max_z_dm,
        display_x,
        display_y,
        display_z,
        raw: payload.to_vec(),
    })
}

fn decode_speaker_location(payload: &[u8]) -> Result<CtaSpeakerLocationDataBlock, ExtensionError> {
    if payload.len() < 3 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_SPEAKER_LOCATION,
            length: payload.len(),
            minimum: 3,
        });
    }
    let body = &payload[1..];
    let mut entries = Vec::new();
    let mut offset = 0usize;
    while offset < body.len() {
        if body.len() - offset < 2 {
            return Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: CTA_EXT_SPEAKER_LOCATION,
                length: payload.len(),
                minimum: 1 + offset + 2,
            });
        }
        let flags = body[offset];
        let location = body[offset + 1];
        let coordinates = if flags & 0x40 != 0 && body.len() - offset >= 5 {
            Some(CtaSpeakerCoordinates {
                x: body[offset + 2] as i8,
                y: body[offset + 3] as i8,
                z: body[offset + 4] as i8,
            })
        } else {
            None
        };
        offset += if coordinates.is_some() { 5 } else { 2 };
        entries.push(CtaSpeakerLocation {
            flags,
            location,
            coordinates,
        });
    }
    Ok(CtaSpeakerLocationDataBlock { entries })
}

fn decode_vesa_display_device(payload: &[u8]) -> Result<CtaVesaDisplayDevice, ExtensionError> {
    if payload.len() != 31 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_VESA_DISPLAY_DEVICE,
            length: payload.len(),
            minimum: 31,
        });
    }
    let x = &payload[1..];
    let orientation = x[0x0A];
    let default_orientation = match (orientation >> 6) & 0x03 {
        0 => CtaVesaDefaultOrientation::Landscape,
        1 => CtaVesaDefaultOrientation::Portrait,
        2 => CtaVesaDefaultOrientation::NotFixed,
        _ => CtaVesaDefaultOrientation::Undefined,
    };
    let rotation_capability = match (orientation >> 4) & 0x03 {
        0 => CtaVesaRotationCapability::None,
        1 => CtaVesaRotationCapability::Clockwise90,
        2 => CtaVesaRotationCapability::CounterClockwise90,
        _ => CtaVesaRotationCapability::EitherDirection,
    };
    let zero_pixel_location = match (orientation >> 2) & 0x03 {
        0 => CtaVesaZeroPixelLocation::UpperLeft,
        1 => CtaVesaZeroPixelLocation::UpperRight,
        2 => CtaVesaZeroPixelLocation::LowerLeft,
        _ => CtaVesaZeroPixelLocation::LowerRight,
    };
    let scan_direction = match orientation & 0x03 {
        0 => CtaVesaScanDirection::NotDefined,
        1 => CtaVesaScanDirection::MajorAxisFast,
        2 => CtaVesaScanDirection::MinorAxisFast,
        _ => CtaVesaScanDirection::Reserved,
    };
    let dithering_byte = x[0x0E];
    let dithering = match dithering_byte >> 6 {
        0 => CtaVesaDithering::None,
        1 => CtaVesaDithering::Spatial,
        2 => CtaVesaDithering::Temporal,
        _ => CtaVesaDithering::SpatialAndTemporal,
    };
    let frame_rate_byte = x[0x11];
    let frame_rate_conversion = match frame_rate_byte >> 6 {
        0 => CtaVesaFrameRateConversion::None,
        1 => CtaVesaFrameRateConversion::SingleBuffering,
        2 => CtaVesaFrameRateConversion::DoubleBuffering,
        _ => CtaVesaFrameRateConversion::Advanced,
    };
    let count = usize::from(x[0x15] & 0x03);
    let mut additional_primaries = Vec::with_capacity(count);
    if count >= 1 {
        additional_primaries.push(CtaVesaChromaticity {
            x_raw: (u16::from(x[0x16]) << 2) | u16::from(x[0x14] >> 6),
            y_raw: (u16::from(x[0x17]) << 2) | u16::from((x[0x14] >> 4) & 0x03),
        });
    }
    if count >= 2 {
        additional_primaries.push(CtaVesaChromaticity {
            x_raw: (u16::from(x[0x18]) << 2) | u16::from((x[0x14] >> 2) & 0x03),
            y_raw: (u16::from(x[0x19]) << 2) | u16::from(x[0x14] & 0x03),
        });
    }
    if count >= 3 {
        additional_primaries.push(CtaVesaChromaticity {
            x_raw: (u16::from(x[0x1A]) << 2) | u16::from(x[0x15] >> 6),
            y_raw: (u16::from(x[0x1B]) << 2) | u16::from((x[0x15] >> 4) & 0x03),
        });
    }
    Ok(CtaVesaDisplayDevice {
        interface: CtaVesaDisplayInterface::decode(x[0]),
        interface_version_major: x[1] >> 4,
        interface_version_minor: x[1] & 0x0F,
        content_protection: CtaVesaContentProtection::from_byte(x[2]),
        min_clock_mhz: x[3] >> 2,
        max_clock_mhz: (u16::from(x[3] & 0x03) << 8) | u16::from(x[4]),
        native_width: u16::from_le_bytes([x[5], x[6]]),
        native_height: u16::from_le_bytes([x[7], x[8]]),
        aspect_ratio_raw: x[9],
        default_orientation,
        rotation_capability,
        zero_pixel_location,
        scan_direction,
        subpixel_layout: CtaVesaSubpixelLayout::from_byte(x[0x0B]),
        horizontal_pitch_hundredths_mm: x[0x0C],
        vertical_pitch_hundredths_mm: x[0x0D],
        dithering,
        direct_drive: dithering_byte & 0x20 != 0,
        overdrive_not_recommended: dithering_byte & 0x10 != 0,
        deinterlacing: dithering_byte & 0x08 != 0,
        audio_support: x[0x0F] & 0x80 != 0,
        separate_audio_inputs: x[0x0F] & 0x40 != 0,
        audio_input_override: x[0x0F] & 0x20 != 0,
        audio_delay_raw: x[0x10],
        frame_rate_conversion,
        frame_rate_deviation_fps: frame_rate_byte & 0x3F,
        nominal_frame_rate_fps: x[0x12],
        interface_color_depth_bpc: (x[0x13] >> 4) + 1,
        display_color_depth_bpc: (x[0x13] & 0x0F) + 1,
        additional_primaries,
        response_time_ms: x[0x1C] & 0x7F,
        response_time_white_to_black: x[0x1C] & 0x80 != 0,
        horizontal_overscan_percent: x[0x1D] >> 4,
        vertical_overscan_percent: x[0x1D] & 0x0F,
    })
}

fn decode_dolby_vision_chromaticity(lo: u8, hi_x: u8, hi_y: u8) -> CtaDolbyVisionChromaticity {
    CtaDolbyVisionChromaticity {
        x: u16::from(lo >> 4) | (u16::from(hi_x) << 4),
        y: u16::from(lo & 0x0F) | (u16::from(hi_y) << 4),
    }
}

fn decode_dolby_vision_v0(payload: &[u8]) -> Result<CtaDolbyVisionV0, ExtensionError> {
    if payload.len() < 21 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_VENDOR_SPECIFIC_VIDEO,
            length: payload.len(),
            minimum: 21,
        });
    }
    let x = &payload[4..];
    let b0 = x[0];
    Ok(CtaDolbyVisionV0 {
        supports_yuv422_12bit: b0 & 0x01 != 0,
        supports_2160p60: b0 & 0x02 != 0,
        supports_global_dimming: b0 & 0x04 != 0,
        red: decode_dolby_vision_chromaticity(x[1], x[2], x[3]),
        green: decode_dolby_vision_chromaticity(x[4], x[5], x[6]),
        blue: decode_dolby_vision_chromaticity(x[7], x[8], x[9]),
        white: decode_dolby_vision_chromaticity(x[10], x[11], x[12]),
        target_min_pq: (u16::from(x[14]) << 4) | u16::from(x[13] >> 4),
        target_max_pq: (u16::from(x[15]) << 4) | u16::from(x[13] & 0x0F),
        dm_version_major: x[16] >> 4,
        dm_version_minor: x[16] & 0x0F,
        raw: payload.to_vec(),
    })
}

fn decode_dolby_vision_v1(payload: &[u8]) -> Result<CtaDolbyVisionV1, ExtensionError> {
    if payload.len() < 11 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_VENDOR_SPECIFIC_VIDEO,
            length: payload.len(),
            minimum: 11,
        });
    }
    let x = &payload[4..];
    let b0 = x[0];
    let (red, green, blue) = if x.len() == 10 {
        let direct = |xi: u8, yi: u8| CtaDolbyVisionChromaticity {
            x: u16::from(xi) * 16,
            y: u16::from(yi) * 16,
        };
        (direct(x[4], x[5]), direct(x[6], x[7]), direct(x[8], x[9]))
    } else {
        let rx = 160 + u16::from(x[6] >> 3);
        let ry = 64 + u16::from(((x[6] & 0x07) << 2) | (x[4] & 0x01) | ((x[5] & 0x01) << 1));
        let gx = u16::from(x[4] >> 1);
        let gy = 128 + u16::from(x[5] >> 1);
        let bx = 32 + u16::from(x[3] >> 5);
        let by = 8 + u16::from((x[3] >> 2) & 0x07);
        (
            CtaDolbyVisionChromaticity {
                x: rx * 16,
                y: ry * 16,
            },
            CtaDolbyVisionChromaticity {
                x: gx * 16,
                y: gy * 16,
            },
            CtaDolbyVisionChromaticity {
                x: bx * 16,
                y: by * 16,
            },
        )
    };
    Ok(CtaDolbyVisionV1 {
        supports_yuv422_12bit: b0 & 0x01 != 0,
        supports_2160p60: b0 & 0x02 != 0,
        dm_version: ((b0 >> 2) & 0x07) + 2,
        supports_global_dimming: x[1] & 0x01 != 0,
        target_max_luminance_code: x[1] >> 1,
        p3d65_colorimetry: x[2] & 0x01 != 0,
        target_min_luminance_code: x[2] >> 1,
        supports_low_latency: x[3] & 0x01 != 0,
        red,
        green,
        blue,
        raw: payload.to_vec(),
    })
}

fn decode_dolby_vision_v2(payload: &[u8]) -> Result<CtaDolbyVisionV2, ExtensionError> {
    if payload.len() < 11 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_VENDOR_SPECIFIC_VIDEO,
            length: payload.len(),
            minimum: 11,
        });
    }
    let x = &payload[4..];
    let (b0, b1, b2, b3, b4, b5, b6) = (x[0], x[1], x[2], x[3], x[4], x[5], x[6]);
    let deep_color_444 = match ((b3 & 0x01) << 1) | (b4 & 0x01) {
        0 => CtaDolbyVisionDeepColor::NotSupported,
        1 => CtaDolbyVisionDeepColor::Bit10,
        2 => CtaDolbyVisionDeepColor::Bit12,
        _ => CtaDolbyVisionDeepColor::Reserved,
    };
    Ok(CtaDolbyVisionV2 {
        supports_yuv422_12bit: b0 & 0x01 != 0,
        supports_backlight_control: b0 & 0x02 != 0,
        dm_version: ((b0 >> 2) & 0x07) + 2,
        supports_global_dimming: b1 & 0x04 != 0,
        backlight_min_luminance_nits: 25 + (b1 & 0x03) * 25,
        interface: CtaDolbyVisionInterface::from_code(b2),
        target_min_pq: 20 * u16::from(b1 >> 3),
        target_max_pq: 2055 + 65 * u16::from(b2 >> 3),
        deep_color_444,
        red: CtaDolbyVisionChromaticity {
            x: (160 + u16::from(b5 >> 3)) * 16,
            y: (64 + u16::from(b6 >> 3)) * 16,
        },
        green: CtaDolbyVisionChromaticity {
            x: u16::from(b3 >> 1) * 16,
            y: (128 + u16::from(b4 >> 1)) * 16,
        },
        blue: CtaDolbyVisionChromaticity {
            x: (32 + u16::from(b5 & 0x07)) * 16,
            y: (8 + u16::from(b6 & 0x07)) * 16,
        },
        raw: payload.to_vec(),
    })
}

fn decode_hdr10_plus(payload: &[u8]) -> Result<CtaHdr10PlusVsvdb, ExtensionError> {
    if payload.len() < 5 {
        return Err(ExtensionError::TruncatedExtendedDataBlock {
            extended_tag: CTA_EXT_VENDOR_SPECIFIC_VIDEO,
            length: payload.len(),
            minimum: 5,
        });
    }
    let flags = payload[4];
    Ok(CtaHdr10PlusVsvdb {
        application_version: flags & 0x03,
        full_frame_peak_luminance_index: (flags >> 2) & 0x03,
        peak_luminance_index: flags >> 4,
        raw: payload.to_vec(),
    })
}

fn write_dolby_vision_12bit_chromaticity(
    payload: &mut [u8],
    offset: usize,
    value: CtaDolbyVisionChromaticity,
    field_x: &'static str,
    field_y: &'static str,
) -> Result<(), ExtensionWriteError> {
    if value.x > 0x0FFF {
        return Err(ExtensionWriteError::InvalidCtaVendorField { field: field_x });
    }
    if value.y > 0x0FFF {
        return Err(ExtensionWriteError::InvalidCtaVendorField { field: field_y });
    }
    payload[offset] = (((value.x & 0x0F) as u8) << 4) | ((value.y & 0x0F) as u8);
    payload[offset + 1] = (value.x >> 4) as u8;
    payload[offset + 2] = (value.y >> 4) as u8;
    Ok(())
}

fn write_dolby_vision_direct_chromaticity(
    payload: &mut [u8],
    offset: usize,
    value: CtaDolbyVisionChromaticity,
    field_x: &'static str,
    field_y: &'static str,
) -> Result<(), ExtensionWriteError> {
    if value.x > 255 * 16 || !value.x.is_multiple_of(16) {
        return Err(ExtensionWriteError::InvalidCtaVendorField { field: field_x });
    }
    if value.y > 255 * 16 || !value.y.is_multiple_of(16) {
        return Err(ExtensionWriteError::InvalidCtaVendorField { field: field_y });
    }
    payload[offset] = (value.x / 16) as u8;
    payload[offset + 1] = (value.y / 16) as u8;
    Ok(())
}

fn dolby_vision_scaled_code(
    value: u16,
    base: u16,
    span: u16,
    field: &'static str,
) -> Result<u16, ExtensionWriteError> {
    if !value.is_multiple_of(16) {
        return Err(ExtensionWriteError::InvalidCtaVendorField { field });
    }
    let scaled = value / 16;
    if scaled < base || scaled > base + span {
        return Err(ExtensionWriteError::InvalidCtaVendorField { field });
    }
    Ok(scaled - base)
}

fn encode_dolby_vision_v0(block: &CtaDolbyVisionV0) -> Result<CtaDataBlock, ExtensionWriteError> {
    let mut payload = vendor_specific_video_payload_template(&block.raw, DOLBY_OUI, 21)?;
    if block.target_min_pq > 0x0FFF {
        return Err(ExtensionWriteError::InvalidCtaVendorField {
            field: "target_min_pq",
        });
    }
    if block.target_max_pq > 0x0FFF {
        return Err(ExtensionWriteError::InvalidCtaVendorField {
            field: "target_max_pq",
        });
    }
    if block.dm_version_major > 0x0F {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "dm_version_major",
            value: block.dm_version_major,
            maximum: 0x0F,
        });
    }
    if block.dm_version_minor > 0x0F {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "dm_version_minor",
            value: block.dm_version_minor,
            maximum: 0x0F,
        });
    }
    let flags = u8::from(block.supports_yuv422_12bit)
        | (u8::from(block.supports_2160p60) << 1)
        | (u8::from(block.supports_global_dimming) << 2);
    payload[4] = (payload[4] & 0xF8) | flags;
    write_dolby_vision_12bit_chromaticity(&mut payload, 5, block.red, "red.x", "red.y")?;
    write_dolby_vision_12bit_chromaticity(&mut payload, 8, block.green, "green.x", "green.y")?;
    write_dolby_vision_12bit_chromaticity(&mut payload, 11, block.blue, "blue.x", "blue.y")?;
    write_dolby_vision_12bit_chromaticity(&mut payload, 14, block.white, "white.x", "white.y")?;
    payload[17] =
        (((block.target_min_pq & 0x0F) as u8) << 4) | ((block.target_max_pq & 0x0F) as u8);
    payload[18] = (block.target_min_pq >> 4) as u8;
    payload[19] = (block.target_max_pq >> 4) as u8;
    payload[20] = (block.dm_version_major << 4) | block.dm_version_minor;
    Ok(CtaDataBlock { tag: 7, payload })
}

fn encode_dolby_vision_v1(block: &CtaDolbyVisionV1) -> Result<CtaDataBlock, ExtensionWriteError> {
    let mut payload = vendor_specific_video_payload_template(&block.raw, DOLBY_OUI, 11)?;
    if !(2..=9).contains(&block.dm_version) {
        return Err(ExtensionWriteError::InvalidCtaVendorField {
            field: "dm_version",
        });
    }
    if block.target_min_luminance_code > 0x7F {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "target_min_luminance_code",
            value: block.target_min_luminance_code,
            maximum: 0x7F,
        });
    }
    if block.target_max_luminance_code > 0x7F {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "target_max_luminance_code",
            value: block.target_max_luminance_code,
            maximum: 0x7F,
        });
    }
    payload[4] = (1 << 5)
        | ((block.dm_version - 2) << 2)
        | (u8::from(block.supports_2160p60) << 1)
        | u8::from(block.supports_yuv422_12bit);
    payload[5] = (block.target_max_luminance_code << 1) | u8::from(block.supports_global_dimming);
    payload[6] = (block.target_min_luminance_code << 1) | u8::from(block.p3d65_colorimetry);
    if payload.len() == 14 {
        payload[7] = (payload[7] & 0xFE) | u8::from(block.supports_low_latency);
        write_dolby_vision_direct_chromaticity(&mut payload, 8, block.red, "red.x", "red.y")?;
        write_dolby_vision_direct_chromaticity(
            &mut payload,
            10,
            block.green,
            "green.x",
            "green.y",
        )?;
        write_dolby_vision_direct_chromaticity(&mut payload, 12, block.blue, "blue.x", "blue.y")?;
    } else {
        let rx = dolby_vision_scaled_code(block.red.x, 160, 31, "red.x")?;
        let ry = dolby_vision_scaled_code(block.red.y, 64, 31, "red.y")?;
        let gx = dolby_vision_scaled_code(block.green.x, 0, 127, "green.x")?;
        let gy = dolby_vision_scaled_code(block.green.y, 128, 127, "green.y")?;
        let bx = dolby_vision_scaled_code(block.blue.x, 32, 7, "blue.x")?;
        let by = dolby_vision_scaled_code(block.blue.y, 8, 7, "blue.y")?;
        payload[7] = ((bx as u8) << 5)
            | ((by as u8) << 2)
            | (payload[7] & 0x02)
            | u8::from(block.supports_low_latency);
        payload[8] = ((gx as u8) << 1) | ((ry & 1) as u8);
        payload[9] = ((gy as u8) << 1) | (((ry >> 1) & 1) as u8);
        payload[10] = ((rx as u8) << 3) | (((ry >> 2) & 0x07) as u8);
    }
    Ok(CtaDataBlock { tag: 7, payload })
}

fn encode_dolby_vision_v2(block: &CtaDolbyVisionV2) -> Result<CtaDataBlock, ExtensionWriteError> {
    let mut payload = vendor_specific_video_payload_template(&block.raw, DOLBY_OUI, 11)?;
    if !(2..=9).contains(&block.dm_version) {
        return Err(ExtensionWriteError::InvalidCtaVendorField {
            field: "dm_version",
        });
    }
    if !matches!(block.backlight_min_luminance_nits, 25 | 50 | 75 | 100) {
        return Err(ExtensionWriteError::InvalidCtaVendorField {
            field: "backlight_min_luminance_nits",
        });
    }
    if block.target_min_pq > 620 || !block.target_min_pq.is_multiple_of(20) {
        return Err(ExtensionWriteError::InvalidCtaVendorField {
            field: "target_min_pq",
        });
    }
    if !(2055..=4070).contains(&block.target_max_pq)
        || !(block.target_max_pq - 2055).is_multiple_of(65)
    {
        return Err(ExtensionWriteError::InvalidCtaVendorField {
            field: "target_max_pq",
        });
    }
    let dm_code = (block.dm_version - 2) & 0x07;
    let min_pq_code = (block.target_min_pq / 20) as u8;
    let max_pq_code = ((block.target_max_pq - 2055) / 65) as u8;
    let backlight_code = (block.backlight_min_luminance_nits - 25) / 25;
    let deep_color_code = match block.deep_color_444 {
        CtaDolbyVisionDeepColor::NotSupported => 0u8,
        CtaDolbyVisionDeepColor::Bit10 => 1,
        CtaDolbyVisionDeepColor::Bit12 => 2,
        CtaDolbyVisionDeepColor::Reserved => 3,
    };
    payload[4] = (2 << 5)
        | (dm_code << 2)
        | (u8::from(block.supports_backlight_control) << 1)
        | u8::from(block.supports_yuv422_12bit);
    payload[5] =
        (min_pq_code << 3) | (u8::from(block.supports_global_dimming) << 2) | backlight_code;
    payload[6] = (max_pq_code << 3) | (payload[6] & 0x04) | block.interface.to_code();
    let rx = dolby_vision_scaled_code(block.red.x, 160, 31, "red.x")?;
    let ry = dolby_vision_scaled_code(block.red.y, 64, 31, "red.y")?;
    let gx = dolby_vision_scaled_code(block.green.x, 0, 127, "green.x")?;
    let gy = dolby_vision_scaled_code(block.green.y, 128, 127, "green.y")?;
    let bx = dolby_vision_scaled_code(block.blue.x, 32, 7, "blue.x")?;
    let by = dolby_vision_scaled_code(block.blue.y, 8, 7, "blue.y")?;
    payload[7] = ((gx as u8) << 1) | ((deep_color_code >> 1) & 1);
    payload[8] = ((gy as u8) << 1) | (deep_color_code & 1);
    payload[9] = ((rx as u8) << 3) | (bx as u8);
    payload[10] = ((ry as u8) << 3) | (by as u8);
    Ok(CtaDataBlock { tag: 7, payload })
}

fn encode_hdr10_plus(block: &CtaHdr10PlusVsvdb) -> Result<CtaDataBlock, ExtensionWriteError> {
    let mut payload = vendor_specific_video_payload_template(&block.raw, HDR10_PLUS_OUI, 5)?;
    if block.application_version > 3 {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "application_version",
            value: block.application_version,
            maximum: 3,
        });
    }
    if block.full_frame_peak_luminance_index > 3 {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "full_frame_peak_luminance_index",
            value: block.full_frame_peak_luminance_index,
            maximum: 3,
        });
    }
    if block.peak_luminance_index > 15 {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "peak_luminance_index",
            value: block.peak_luminance_index,
            maximum: 15,
        });
    }
    payload[4] = (block.peak_luminance_index << 4)
        | (block.full_frame_peak_luminance_index << 2)
        | block.application_version;
    Ok(CtaDataBlock { tag: 7, payload })
}

fn encode_hdmi_audio(block: &CtaHdmiAudio) -> Result<CtaDataBlock, ExtensionWriteError> {
    if block.raw.first().copied() != Some(0x12) {
        return Err(ExtensionWriteError::InvalidCtaExtendedPayload {
            expected_tag: 0x12,
            actual_tag: block.raw.first().copied(),
            length: block.raw.len(),
        });
    }
    if block.raw.len() < 3 {
        return Err(ExtensionWriteError::CtaPayloadTooShort {
            tag: 7,
            length: block.raw.len(),
            minimum: 3,
        });
    }
    if !(1..=4).contains(&block.max_streams) {
        return Err(ExtensionWriteError::InvalidCtaHdmiAudioStreamCount {
            count: block.max_streams,
        });
    }
    let descriptor_count = block.descriptors_3d.len();
    if descriptor_count > 7 {
        return Err(ExtensionWriteError::InvalidCtaHdmiAudioDescriptorCount {
            count: descriptor_count,
        });
    }
    if block.descriptors_3d.is_empty() == block.speaker_allocation_3d.is_some() {
        return Err(ExtensionWriteError::InvalidCtaHdmiAudioLayout);
    }

    // Keep trailing bytes from the original payload after rebuilding the
    // descriptors, so malformed extra bytes still survive a typed round-trip.
    let original_count = usize::from(block.raw[2] & 0x07);
    let original_minimum = 3 + original_count * 4 + if original_count > 0 { 4 } else { 0 };
    let trailing = block.raw.get(original_minimum..).unwrap_or(&[]);

    let mut payload = Vec::with_capacity(
        3 + descriptor_count * 4 + if descriptor_count > 0 { 4 } else { 0 } + trailing.len(),
    );
    payload.push(0x12);
    payload.push(
        (block.raw[1] & 0xF8)
            | ((block.max_streams - 1) & 0x03)
            | (u8::from(block.ms_non_mixed) << 2),
    );
    payload.push((block.raw[2] & 0xF8) | ((descriptor_count as u8) & 0x07));
    for (index, descriptor) in block.descriptors_3d.iter().enumerate() {
        if !(1..=15).contains(&descriptor.format) {
            return Err(ExtensionWriteError::InvalidCtaAudioFormat {
                index,
                format: descriptor.format,
            });
        }
        if !(1..=32).contains(&descriptor.channels) {
            return Err(ExtensionWriteError::InvalidCtaHdmiAudio3dChannels {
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
        let offset = 3 + index * 4;
        let template = block.raw.get(offset..offset + 4).unwrap_or(&[0; 4]);
        payload.push((template[0] & 0xF0) | descriptor.format);
        payload.push((template[1] & 0xE0) | (descriptor.channels - 1));
        payload.push((template[2] & 0x80) | descriptor.sample_rates);
        payload.push(descriptor.format_specific);
    }
    if let Some(allocation) = &block.speaker_allocation_3d {
        let layout_code = allocation.layout.code();
        if layout_code > 0x0F {
            return Err(ExtensionWriteError::InvalidCtaField {
                field: "hdmi_audio_3d_layout",
                value: layout_code,
                maximum: 0x0F,
            });
        }
        let offset = 3 + descriptor_count * 4;
        let reserved_low = block.raw.get(offset + 3).map_or(0, |byte| byte & 0x0F);
        payload.extend_from_slice(&allocation.speakers.raw_mask);
        payload.push((layout_code << 4) | reserved_low);
    }
    payload.extend_from_slice(trailing);
    Ok(CtaDataBlock { tag: 7, payload })
}

fn encode_dolby_audio(block: &CtaDolbyAudio) -> Result<CtaDataBlock, ExtensionWriteError> {
    let mut payload = vendor_specific_audio_payload_template(&block.raw, DOLBY_OUI, 6)?;
    if !(1..=8).contains(&block.version) {
        return Err(ExtensionWriteError::InvalidCtaVendorField { field: "version" });
    }
    payload[4] = (payload[4] & 0x08)
        | (u8::from(block.headphone_playback_only) << 7)
        | (u8::from(block.height_speaker_zone_present) << 6)
        | (u8::from(block.surround_speaker_zone_present) << 5)
        | (u8::from(block.center_speaker_zone_present) << 4)
        | (block.version - 1);
    payload[5] = (payload[5] & 0xFE) | u8::from(block.mat_pcm_48khz_only);
    Ok(CtaDataBlock { tag: 7, payload })
}

fn encode_info_frame_data_block(
    block: &CtaInfoFrameDataBlock,
) -> Result<CtaDataBlock, ExtensionWriteError> {
    if block.raw.first().copied() != Some(CTA_EXT_INFO_FRAME_DATA_BLOCK) {
        return Err(ExtensionWriteError::InvalidCtaExtendedPayload {
            expected_tag: CTA_EXT_INFO_FRAME_DATA_BLOCK,
            actual_tag: block.raw.first().copied(),
            length: block.raw.len(),
        });
    }
    if block.raw.len() < 3 {
        return Err(ExtensionWriteError::CtaPayloadTooShort {
            tag: 7,
            length: block.raw.len(),
            minimum: 3,
        });
    }
    if block.header.len() > 7 {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "header_length",
            value: block.header.len().min(usize::from(u8::MAX)) as u8,
            maximum: 7,
        });
    }
    let mut payload = Vec::with_capacity(
        3 + block.header.len()
            + block
                .entries
                .iter()
                .map(|entry| if entry.info_frame_type == 1 { 4 } else { 1 })
                .sum::<usize>(),
    );
    payload.push(CTA_EXT_INFO_FRAME_DATA_BLOCK);
    payload.push(((block.header.len() as u8) << 5) | (block.raw[1] & 0x1F));
    payload.push(block.vsif_count);
    payload.extend_from_slice(&block.header);
    for entry in &block.entries {
        if entry.info_frame_type > 0x1F {
            return Err(ExtensionWriteError::InvalidCtaField {
                field: "info_frame_type",
                value: entry.info_frame_type,
                maximum: 0x1F,
            });
        }
        if entry.info_frame_type == 1 {
            let Some(oui) = entry.oui else {
                return Err(ExtensionWriteError::InvalidCtaVendorField { field: "oui" });
            };
            payload.push(1);
            payload.extend_from_slice(&oui);
        } else {
            if entry.oui.is_some() {
                return Err(ExtensionWriteError::InvalidCtaVendorField { field: "oui" });
            }
            payload.push(entry.info_frame_type);
        }
    }
    Ok(CtaDataBlock { tag: 7, payload })
}

fn encode_hdmi_forum_sink_capability(
    block: &CtaHdmiForumSinkCapability,
) -> Result<CtaDataBlock, ExtensionWriteError> {
    let raw = &block.raw;
    if raw.first().copied() != Some(CTA_EXT_HDMI_FORUM_SCDB) {
        return Err(ExtensionWriteError::InvalidCtaExtendedPayload {
            expected_tag: CTA_EXT_HDMI_FORUM_SCDB,
            actual_tag: raw.first().copied(),
            length: raw.len(),
        });
    }
    if raw.len() < 7 {
        return Err(ExtensionWriteError::CtaPayloadTooShort {
            tag: 7,
            length: raw.len(),
            minimum: 7,
        });
    }
    let mut payload = raw.clone();
    payload[3] = block.version;
    let encoded_rate = match block.max_tmds_character_rate_mhz {
        None => 0,
        Some(rate) if rate != 0 && rate % 5 == 0 && rate / 5 <= u16::from(u8::MAX) => {
            (rate / 5) as u8
        }
        Some(rate) => {
            return Err(ExtensionWriteError::InvalidCtaVendorRate {
                field: "max_tmds_character_rate_mhz",
                value: rate,
            });
        }
    };
    let decoded_rate = (raw[4] != 0).then(|| u16::from(raw[4]) * 5);
    if block.max_tmds_character_rate_mhz != decoded_rate {
        payload[4] = encoded_rate;
    }
    payload[5] = block.scdc_flags;
    if let Some(frl) = block.max_frl_rate {
        if frl > 6 {
            return Err(ExtensionWriteError::InvalidCtaField {
                field: "max_frl_rate",
                value: frl,
                maximum: 6,
            });
        }
        payload[6] = (payload[6] & 0x0F) | (frl << 4);
    } else if (raw[6] >> 4) != 0 {
        return Err(ExtensionWriteError::InvalidCtaVendorField {
            field: "max_frl_rate",
        });
    }
    if block.deep_color_420_flags > 0x0F {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "deep_color_420_flags",
            value: block.deep_color_420_flags,
            maximum: 0x0F,
        });
    }
    payload[6] = (payload[6] & 0xF0) | (block.deep_color_420_flags & 0x0F);
    if let Some(flags) = block.vrr_flags {
        if raw.len() <= 7 {
            return Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: raw.len(),
                minimum: 8,
            });
        }
        payload[7] = flags;
    } else if raw.len() > 7 && raw[7] != 0 {
        return Err(ExtensionWriteError::InvalidCtaVendorField { field: "vrr_flags" });
    }
    if let (Some(min), Some(max)) = (block.vrr_min_hz, block.vrr_max_hz)
        && max > 0
        && u16::from(min) > max
    {
        return Err(ExtensionWriteError::InvalidRefreshRateRange {
            min_refresh_hz: min,
            max_refresh_hz: max as u8,
        });
    }
    if let Some(min) = block.vrr_min_hz {
        if min > 63 {
            return Err(ExtensionWriteError::InvalidCtaField {
                field: "vrr_min_hz",
                value: min,
                maximum: 63,
            });
        }
        if raw.len() <= 8 {
            return Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: raw.len(),
                minimum: 9,
            });
        }
        payload[8] = (payload[8] & 0xC0) | (min & 0x3F);
    }
    if let Some(max) = block.vrr_max_hz {
        if max > 1023 {
            return Err(ExtensionWriteError::InvalidCtaVendorField {
                field: "vrr_max_hz",
            });
        }
        if raw.len() <= 9 {
            return Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: raw.len(),
                minimum: 10,
            });
        }
        let upper = ((max >> 8) & 0x03) as u8;
        payload[8] = (payload[8] & 0x3F) | (upper << 6);
        payload[9] = (max & 0xFF) as u8;
    }
    if let Some(flags) = block.dsc_flags {
        if raw.len() <= 10 {
            return Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: raw.len(),
                minimum: 11,
            });
        }
        payload[10] = flags;
    }
    if let Some(slices) = block.dsc_max_slices {
        if raw.len() <= 11 {
            return Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: raw.len(),
                minimum: 12,
            });
        }
        payload[11] = slices;
    }
    if let Some(chunks) = block.dsc_total_chunk_kbytes {
        if raw.len() <= 12 {
            return Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: raw.len(),
                minimum: 13,
            });
        }
        payload[12] = chunks;
    }
    Ok(CtaDataBlock { tag: 7, payload })
}

fn encode_native_video_resolution(
    block: &CtaNativeVideoResolution,
) -> Result<CtaDataBlock, ExtensionWriteError> {
    let raw = &block.raw;
    if raw.first().copied() != Some(CTA_EXT_NATIVE_VIDEO_RESOLUTION) {
        return Err(ExtensionWriteError::InvalidCtaExtendedPayload {
            expected_tag: CTA_EXT_NATIVE_VIDEO_RESOLUTION,
            actual_tag: raw.first().copied(),
            length: raw.len(),
        });
    }
    if raw.len() < 2 {
        return Err(ExtensionWriteError::CtaPayloadTooShort {
            tag: 7,
            length: raw.len(),
            minimum: 2,
        });
    }
    let mut payload = raw.clone();
    payload[1] = block.short_video_reference;
    if payload.len() > 2 {
        payload[2] = block.flags;
    } else if block.flags != 0 {
        return Err(ExtensionWriteError::CtaPayloadTooShort {
            tag: 7,
            length: raw.len(),
            minimum: 3,
        });
    }
    let has_image_size = block.flags & 0x01 != 0;
    match (has_image_size, block.image_size) {
        (true, Some(size)) => {
            if payload.len() < 7 {
                return Err(ExtensionWriteError::CtaPayloadTooShort {
                    tag: 7,
                    length: raw.len(),
                    minimum: 7,
                });
            }
            payload[3..5].copy_from_slice(&size.width.to_le_bytes());
            payload[5..7].copy_from_slice(&size.height.to_le_bytes());
        }
        (true, None) => {
            return Err(ExtensionWriteError::InvalidCtaNativeVideoResolutionLayout {
                reason: "image-size flag is set without an image size",
            });
        }
        (false, Some(_)) => {
            return Err(ExtensionWriteError::InvalidCtaNativeVideoResolutionLayout {
                reason: "image size requires the flags bit 0",
            });
        }
        (false, None) => {}
    }
    Ok(CtaDataBlock { tag: 7, payload })
}

fn encode_vtdb_type8(block: &CtaVtdbType8) -> Result<CtaDataBlock, ExtensionWriteError> {
    if block.code_type > 3 {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "code_type",
            value: block.code_type,
            maximum: 3,
        });
    }
    if !matches!(block.code_size, 1 | 2) {
        return Err(ExtensionWriteError::InvalidCtaVtdbLength {
            extended_tag: CTA_EXT_VTDB_TYPE_8,
            length: 2,
            reason: "Type VIII code size must be 1 or 2 bytes",
        });
    }
    if block.codes.is_empty() {
        return Err(ExtensionWriteError::InvalidCtaVtdbLength {
            extended_tag: CTA_EXT_VTDB_TYPE_8,
            length: 2,
            reason: "Type VIII block requires at least one timing code",
        });
    }
    let mut revision = (block.code_type << 6) | 1;
    if block.ycbcr420 {
        revision |= 0x20;
    }
    if block.code_size == 2 {
        revision |= 0x08;
    }
    let mut payload = Vec::with_capacity(2 + block.codes.len() * usize::from(block.code_size));
    payload.push(CTA_EXT_VTDB_TYPE_8);
    payload.push(revision);
    for &code in &block.codes {
        if block.code_size == 1 {
            if code > u16::from(u8::MAX) {
                return Err(ExtensionWriteError::InvalidCtaVtdbLength {
                    extended_tag: CTA_EXT_VTDB_TYPE_8,
                    length: payload.len() + 1,
                    reason: "one-byte Type VIII timing code exceeds 0xFF",
                });
            }
            payload.push(code as u8);
        } else {
            payload.extend_from_slice(&code.to_le_bytes());
        }
    }
    if payload.len() > 0x1F {
        return Err(ExtensionWriteError::CtaPayloadTooLong {
            length: payload.len(),
            maximum: 0x1F,
        });
    }
    Ok(CtaDataBlock { tag: 7, payload })
}

fn encode_hdmi_forum_sbtm(block: &CtaHdmiForumSbtm) -> Result<CtaDataBlock, ExtensionWriteError> {
    if block.version > 0x0F {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "version",
            value: block.version,
            maximum: 0x0F,
        });
    }
    let header = (block.grdm_support.bits() << 5) | block.version;
    let mut payload = vec![CTA_EXT_HDMI_FORUM_SBTM];
    if let Some(drdm) = &block.drdm {
        payload.push(header | 0x80);
        payload.push(
            (drdm.gamut.bits() << 6)
                | (u8::from(drdm.max_rgb) << 5)
                | (u8::from(drdm.use_hgig_drdm) << 4)
                | drdm.hgig_drdm.code(),
        );
        if let CtaSbtmHgigDrdm::Reserved(code) = drdm.hgig_drdm
            && !(5..=7).contains(&code)
        {
            return Err(ExtensionWriteError::InvalidCtaSbtmLayout {
                reason: "reserved HGIG D-RDM code must be in 5..=7",
            });
        }
        match (drdm.gamut, drdm.chromaticities) {
            (CtaSbtmGamut::Explicit, Some(chromaticities)) => {
                for point in [
                    chromaticities.red,
                    chromaticities.green,
                    chromaticities.blue,
                    chromaticities.white,
                ] {
                    payload.extend_from_slice(&point.x_raw.to_le_bytes());
                    payload.extend_from_slice(&point.y_raw.to_le_bytes());
                }
            }
            (CtaSbtmGamut::Explicit, None) => {
                return Err(ExtensionWriteError::InvalidCtaSbtmLayout {
                    reason: "explicit gamut requires chromaticities",
                });
            }
            (_, Some(_)) => {
                return Err(ExtensionWriteError::InvalidCtaSbtmLayout {
                    reason: "non-explicit gamut cannot carry chromaticities",
                });
            }
            (_, None) => {}
        }
        if drdm.hgig_drdm.is_active() {
            if drdm.brightness.is_some() {
                return Err(ExtensionWriteError::InvalidCtaSbtmLayout {
                    reason: "an active HGIG D-RDM selection cannot carry brightness fields",
                });
            }
        } else {
            let Some(brightness) = &drdm.brightness else {
                return Err(ExtensionWriteError::InvalidCtaSbtmLayout {
                    reason: "a non-HGIG D-RDM block requires brightness fields",
                });
            };
            payload.push(brightness.min_brightness_10_raw);
            payload.push(brightness.peak_brightness_100_raw);
            if brightness.tone_mapping_points.len() > 4 {
                return Err(ExtensionWriteError::InvalidCtaSbtmLayout {
                    reason: "more than four tone-mapping points",
                });
            }
            for point in &brightness.tone_mapping_points {
                payload.push(point.percentage_raw);
                payload.push(point.peak_brightness_raw);
            }
        }
    } else {
        payload.push(header);
    }
    if payload.len() > 0x1F {
        return Err(ExtensionWriteError::CtaPayloadTooLong {
            length: payload.len(),
            maximum: 0x1F,
        });
    }
    Ok(CtaDataBlock { tag: 7, payload })
}

fn encode_room_configuration(
    block: &CtaRoomConfiguration,
) -> Result<CtaDataBlock, ExtensionWriteError> {
    let raw = &block.raw;
    if raw.first().copied() != Some(CTA_EXT_ROOM_CONFIGURATION) {
        return Err(ExtensionWriteError::InvalidCtaExtendedPayload {
            expected_tag: CTA_EXT_ROOM_CONFIGURATION,
            actual_tag: raw.first().copied(),
            length: raw.len(),
        });
    }
    if raw.len() < 5 {
        return Err(ExtensionWriteError::CtaPayloadTooShort {
            tag: 7,
            length: raw.len(),
            minimum: 5,
        });
    }
    let mut payload = raw.clone();
    payload[1] = block.flags;
    payload[2..5].copy_from_slice(&block.speaker_presence_mask.raw_mask);
    let max_coordinates = [block.max_x_dm, block.max_y_dm, block.max_z_dm];
    let has_any_max = max_coordinates.iter().any(Option::is_some);
    if has_any_max && !max_coordinates.iter().all(Option::is_some) {
        return Err(ExtensionWriteError::InvalidCtaRoomConfigurationLayout {
            reason: "maximum coordinates must be all present or all absent",
        });
    }
    if has_any_max {
        if payload.len() < 8 {
            return Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: raw.len(),
                minimum: 8,
            });
        }
        payload[5] = block.max_x_dm.unwrap_or(0);
        payload[6] = block.max_y_dm.unwrap_or(0);
        payload[7] = block.max_z_dm.unwrap_or(0);
    } else if payload.len() > 5 {
        return Err(ExtensionWriteError::InvalidCtaRoomConfigurationLayout {
            reason: "raw payload carries maximum coordinates the view does not represent",
        });
    }
    let display_position = [block.display_x, block.display_y, block.display_z];
    let has_any_position = display_position.iter().any(Option::is_some);
    if has_any_position && !display_position.iter().all(Option::is_some) {
        return Err(ExtensionWriteError::InvalidCtaRoomConfigurationLayout {
            reason: "display position bytes must be all present or all absent",
        });
    }
    if has_any_position {
        if !has_any_max {
            return Err(ExtensionWriteError::InvalidCtaRoomConfigurationLayout {
                reason: "display position requires maximum coordinates",
            });
        }
        if payload.len() < 11 {
            return Err(ExtensionWriteError::CtaPayloadTooShort {
                tag: 7,
                length: raw.len(),
                minimum: 11,
            });
        }
        payload[8] = block.display_x.unwrap_or(0) as u8;
        payload[9] = block.display_y.unwrap_or(0) as u8;
        payload[10] = block.display_z.unwrap_or(0) as u8;
    } else if payload.len() > 8 {
        return Err(ExtensionWriteError::InvalidCtaRoomConfigurationLayout {
            reason: "raw payload carries display position bytes the view does not represent",
        });
    }
    Ok(CtaDataBlock { tag: 7, payload })
}

fn encode_speaker_location(
    block: &CtaSpeakerLocationDataBlock,
) -> Result<CtaDataBlock, ExtensionWriteError> {
    if block.entries.is_empty() {
        return Err(ExtensionWriteError::CtaPayloadTooShort {
            tag: 7,
            length: 1,
            minimum: 3,
        });
    }
    let mut payload = Vec::with_capacity(1 + block.entries.len() * 5);
    payload.push(CTA_EXT_SPEAKER_LOCATION);
    for entry in &block.entries {
        if entry.coordinates.is_some() && entry.flags & 0x40 == 0 {
            return Err(ExtensionWriteError::InvalidCtaSpeakerLocationLayout {
                reason: "coordinates require the coordinate-present flag",
            });
        }
        payload.push(entry.flags);
        payload.push(entry.location);
        if let Some(coordinates) = entry.coordinates {
            payload.push(coordinates.x as u8);
            payload.push(coordinates.y as u8);
            payload.push(coordinates.z as u8);
        }
    }
    if payload.len() > 0x1F {
        return Err(ExtensionWriteError::CtaPayloadTooLong {
            length: payload.len(),
            maximum: 0x1F,
        });
    }
    Ok(CtaDataBlock { tag: 7, payload })
}

fn encode_vesa_display_device(
    block: &CtaVesaDisplayDevice,
) -> Result<CtaDataBlock, ExtensionWriteError> {
    let check_u8 = |field: &'static str, value: u8, maximum: u8| {
        if value > maximum {
            Err(ExtensionWriteError::InvalidCtaField {
                field,
                value,
                maximum,
            })
        } else {
            Ok(())
        }
    };
    check_u8("interface_version_major", block.interface_version_major, 15)?;
    check_u8("interface_version_minor", block.interface_version_minor, 15)?;
    block.interface.validate_for_encoding()?;
    check_u8("min_clock_mhz", block.min_clock_mhz, 63)?;
    if block.max_clock_mhz > 1023 {
        return Err(ExtensionWriteError::InvalidCtaU16Field {
            field: "max_clock_mhz",
            value: block.max_clock_mhz,
            maximum: 1023,
        });
    }
    if block.additional_primaries.len() > 3 {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "additional_primaries",
            value: block.additional_primaries.len().min(255) as u8,
            maximum: 3,
        });
    }
    check_u8(
        "interface_color_depth_bpc",
        block.interface_color_depth_bpc,
        16,
    )?;
    if block.interface_color_depth_bpc == 0 {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "interface_color_depth_bpc",
            value: 0,
            maximum: 16,
        });
    }
    check_u8("display_color_depth_bpc", block.display_color_depth_bpc, 16)?;
    if block.display_color_depth_bpc == 0 {
        return Err(ExtensionWriteError::InvalidCtaField {
            field: "display_color_depth_bpc",
            value: 0,
            maximum: 16,
        });
    }
    check_u8("response_time_ms", block.response_time_ms, 127)?;
    check_u8(
        "frame_rate_deviation_fps",
        block.frame_rate_deviation_fps,
        63,
    )?;
    check_u8(
        "horizontal_overscan_percent",
        block.horizontal_overscan_percent,
        15,
    )?;
    check_u8(
        "vertical_overscan_percent",
        block.vertical_overscan_percent,
        15,
    )?;
    for point in &block.additional_primaries {
        if point.x_raw > 1023 {
            return Err(ExtensionWriteError::InvalidCtaU16Field {
                field: "chromaticity_x",
                value: point.x_raw,
                maximum: 1023,
            });
        }
        if point.y_raw > 1023 {
            return Err(ExtensionWriteError::InvalidCtaU16Field {
                field: "chromaticity_y",
                value: point.y_raw,
                maximum: 1023,
            });
        }
    }
    let orientation = (match block.default_orientation {
        CtaVesaDefaultOrientation::Landscape => 0,
        CtaVesaDefaultOrientation::Portrait => 1,
        CtaVesaDefaultOrientation::NotFixed => 2,
        CtaVesaDefaultOrientation::Undefined => 3,
    } << 6)
        | (match block.rotation_capability {
            CtaVesaRotationCapability::None => 0,
            CtaVesaRotationCapability::Clockwise90 => 1,
            CtaVesaRotationCapability::CounterClockwise90 => 2,
            CtaVesaRotationCapability::EitherDirection => 3,
        } << 4)
        | (match block.zero_pixel_location {
            CtaVesaZeroPixelLocation::UpperLeft => 0,
            CtaVesaZeroPixelLocation::UpperRight => 1,
            CtaVesaZeroPixelLocation::LowerLeft => 2,
            CtaVesaZeroPixelLocation::LowerRight => 3,
        } << 2)
        | match block.scan_direction {
            CtaVesaScanDirection::NotDefined => 0,
            CtaVesaScanDirection::MajorAxisFast => 1,
            CtaVesaScanDirection::MinorAxisFast => 2,
            CtaVesaScanDirection::Reserved => 3,
        };
    let dithering = match block.dithering {
        CtaVesaDithering::None => 0,
        CtaVesaDithering::Spatial => 1,
        CtaVesaDithering::Temporal => 2,
        CtaVesaDithering::SpatialAndTemporal => 3,
    };
    let dithering_byte = (dithering << 6)
        | (u8::from(block.direct_drive) << 5)
        | (u8::from(block.overdrive_not_recommended) << 4)
        | (u8::from(block.deinterlacing) << 3);
    let audio_flags = (u8::from(block.audio_support) << 7)
        | (u8::from(block.separate_audio_inputs) << 6)
        | (u8::from(block.audio_input_override) << 5);
    let frame_rate_conversion = match block.frame_rate_conversion {
        CtaVesaFrameRateConversion::None => 0,
        CtaVesaFrameRateConversion::SingleBuffering => 1,
        CtaVesaFrameRateConversion::DoubleBuffering => 2,
        CtaVesaFrameRateConversion::Advanced => 3,
    };
    let mut payload = Vec::with_capacity(31);
    payload.push(CTA_EXT_VESA_DISPLAY_DEVICE);
    payload.push(block.interface.encode());
    payload.push((block.interface_version_major << 4) | block.interface_version_minor);
    payload.push(block.content_protection.to_byte());
    payload.push((block.min_clock_mhz << 2) | ((block.max_clock_mhz >> 8) & 0x03) as u8);
    payload.push((block.max_clock_mhz & 0xFF) as u8);
    payload.extend_from_slice(&block.native_width.to_le_bytes());
    payload.extend_from_slice(&block.native_height.to_le_bytes());
    payload.push(block.aspect_ratio_raw);
    payload.push(orientation);
    payload.push(block.subpixel_layout.to_byte());
    payload.push(block.horizontal_pitch_hundredths_mm);
    payload.push(block.vertical_pitch_hundredths_mm);
    payload.push(dithering_byte);
    payload.push(audio_flags);
    payload.push(block.audio_delay_raw);
    payload.push((frame_rate_conversion << 6) | (block.frame_rate_deviation_fps & 0x3F));
    payload.push(block.nominal_frame_rate_fps);
    payload
        .push(((block.interface_color_depth_bpc - 1) << 4) | (block.display_color_depth_bpc - 1));
    let mut byte_14 = 0u8;
    let mut byte_15 = (block.additional_primaries.len() as u8) & 0x03;
    let mut high_bytes = [0u8; 6];
    if let Some(point) = block.additional_primaries.first() {
        byte_14 |= ((point.x_raw as u8 & 0x03) << 6) | ((point.y_raw as u8 & 0x03) << 4);
        high_bytes[0] = (point.x_raw >> 2) as u8;
        high_bytes[1] = (point.y_raw >> 2) as u8;
    }
    if let Some(point) = block.additional_primaries.get(1) {
        byte_14 |= ((point.x_raw as u8 & 0x03) << 2) | (point.y_raw as u8 & 0x03);
        high_bytes[2] = (point.x_raw >> 2) as u8;
        high_bytes[3] = (point.y_raw >> 2) as u8;
    }
    if let Some(point) = block.additional_primaries.get(2) {
        byte_15 |= ((point.x_raw as u8 & 0x03) << 6) | ((point.y_raw as u8 & 0x03) << 4);
        high_bytes[4] = (point.x_raw >> 2) as u8;
        high_bytes[5] = (point.y_raw >> 2) as u8;
    }
    payload.push(byte_14);
    payload.push(byte_15);
    payload.extend_from_slice(&high_bytes);
    payload.push((u8::from(block.response_time_white_to_black) << 7) | block.response_time_ms);
    payload.push((block.horizontal_overscan_percent << 4) | block.vertical_overscan_percent);
    Ok(CtaDataBlock { tag: 7, payload })
}

impl CtaDataBlockView {
    /// Encode a typed CTA view without discarding fields represented by the view.
    pub fn to_data_block(&self) -> Result<CtaDataBlock, ExtensionWriteError> {
        (match self {
            Self::Video { modes } => {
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
            }
            Self::Audio { descriptors } => {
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
            }
            Self::SpeakerAllocation(speaker) => Ok(CtaDataBlock {
                tag: 4,
                payload: speaker.raw_mask.to_vec(),
            }),
            Self::Unknown { tag, payload } => Ok(CtaDataBlock {
                tag: *tag,
                payload: payload.clone(),
            }),
            Self::Extended(CtaExtendedDataBlockView::Unknown {
                extended_tag,
                payload,
            }) => {
                let mut encoded = Vec::with_capacity(payload.len() + 1);
                encoded.push(*extended_tag);
                encoded.extend_from_slice(payload);
                Ok(CtaDataBlock {
                    tag: 7,
                    payload: encoded,
                })
            }
            Self::Extended(CtaExtendedDataBlockView::VendorSpecificVideo(block)) => match block {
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
            },
            Self::Extended(CtaExtendedDataBlockView::VendorSpecificAudio(block)) => match block {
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
            },
            Self::Extended(CtaExtendedDataBlockView::VesaDisplayDevice(device)) => {
                encode_vesa_display_device(device)
            }
            Self::Extended(CtaExtendedDataBlockView::AdaptiveSync(adaptive_sync)) => {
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
            }
            Self::Extended(CtaExtendedDataBlockView::InfoFrameDataBlock(info)) => {
                encode_info_frame_data_block(info)
            }
            Self::Extended(CtaExtendedDataBlockView::HdmiForumEeodb(eeodb)) => {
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
            }
            Self::Extended(CtaExtendedDataBlockView::HdmiForumSinkCapability(scdb)) => {
                encode_hdmi_forum_sink_capability(scdb)
            }
            Self::Extended(CtaExtendedDataBlockView::HdmiForumSbtm(sbtm)) => {
                encode_hdmi_forum_sbtm(sbtm)
            }
            Self::Extended(CtaExtendedDataBlockView::VtdbType7 { timing, extra }) => {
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
                let timing_bytes = super::encode_display_id_timing(timing, 0, false, 0x22, 2)?;
                let mut payload = Vec::with_capacity(2 + timing_bytes.len() + extra.len());
                payload.push(0x22);
                payload.push(((extra.len() as u8) << 4) | 2);
                payload.extend_from_slice(&timing_bytes);
                payload.extend_from_slice(extra);
                Ok(CtaDataBlock { tag: 7, payload })
            }
            Self::Extended(CtaExtendedDataBlockView::VtdbType8(block)) => encode_vtdb_type8(block),
            Self::Extended(CtaExtendedDataBlockView::VtdbTypeX { timings }) => {
                let block = DisplayIdDataBlockView::TypeXTiming {
                    timings: timings.clone(),
                }
                .to_data_block()?;
                let mut payload = Vec::with_capacity(2 + block.payload.len());
                payload.push(0x2A);
                payload.push(block.revision);
                payload.extend_from_slice(&block.payload);
                Ok(CtaDataBlock { tag: 7, payload })
            }
            Self::Extended(CtaExtendedDataBlockView::Y420Video { modes }) => {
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
            }
            Self::Extended(CtaExtendedDataBlockView::Y420CapabilityMap { raw }) => {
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
            }
            Self::Extended(CtaExtendedDataBlockView::NativeVideoResolution(block)) => {
                encode_native_video_resolution(block)
            }
            Self::Extended(CtaExtendedDataBlockView::VideoFormatPreference(preference)) => {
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
            }
            Self::Extended(CtaExtendedDataBlockView::HdmiAudio(audio)) => encode_hdmi_audio(audio),
            Self::Extended(CtaExtendedDataBlockView::RoomConfiguration(room)) => {
                encode_room_configuration(room)
            }
            Self::Extended(CtaExtendedDataBlockView::SpeakerLocation(block)) => {
                encode_speaker_location(block)
            }
            Self::VendorSpecific(CtaVendorSpecificBlock::Hdmi14b {
                physical_address,
                max_tmds_clock_mhz,
                deep_color_flags,
                feature_flags,
                raw,
            }) => {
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
            Self::VendorSpecific(CtaVendorSpecificBlock::HdmiForum {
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
            }) => {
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
                    return Err(ExtensionWriteError::InvalidCtaVendorField { field: "vrr_flags" });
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
            Self::VendorSpecific(CtaVendorSpecificBlock::AmdFreeSync {
                version,
                min_refresh_hz,
                max_refresh_hz,
                flags,
                raw,
            }) => {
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
                        write_vendor_optional_byte(&mut payload, raw, 6, None, "max_refresh_hz")?;
                    }
                }
                Ok(CtaDataBlock { tag: 3, payload })
            }
            Self::VendorSpecific(CtaVendorSpecificBlock::DolbyVision { version, raw }) => {
                let mut payload = vendor_payload_template(raw, [0x46, 0xD0, 0x00])?;
                write_vendor_byte(&mut payload, raw, 3, *version, 0)?;
                Ok(CtaDataBlock { tag: 3, payload })
            }
            Self::VendorSpecific(CtaVendorSpecificBlock::Other { oui, payload }) => {
                let mut encoded = Vec::with_capacity(payload.len() + 3);
                encoded.extend_from_slice(oui);
                encoded.extend_from_slice(payload);
                Ok(CtaDataBlock {
                    tag: 3,
                    payload: encoded,
                })
            }
            Self::Extended(CtaExtendedDataBlockView::VideoCapability(capability)) => {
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
            }
            Self::Extended(CtaExtendedDataBlockView::Colorimetry(colorimetry)) => {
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
            }
            Self::Extended(CtaExtendedDataBlockView::HdrStaticMetadata {
                eotf_flags,
                metadata_descriptor_flags,
                max_luminance,
                max_frame_average_luminance,
                min_luminance,
                raw,
            }) => {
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
            }
            Self::Extended(CtaExtendedDataBlockView::HdrDynamicMetadata { entries, .. }) => {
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
            }
        })
        .and_then(validate_typed_cta_data_block)
    }
}
fn validate_typed_cta_data_block(block: CtaDataBlock) -> Result<CtaDataBlock, ExtensionWriteError> {
    if block.tag > 0x07 {
        return Err(ExtensionWriteError::InvalidCtaTag { tag: block.tag });
    }
    if block.payload.len() > 0x1F {
        return Err(ExtensionWriteError::CtaPayloadTooLong {
            length: block.payload.len(),
            maximum: 0x1F,
        });
    }
    Ok(block)
}
impl CtaDataBlock {
    /// Encode this block as a CTA data-block header followed by its payload.
    pub fn encode(&self) -> Result<Vec<u8>, ExtensionWriteError> {
        const MAX_PAYLOAD_LENGTH: usize = 0x1F;

        if self.tag > 0x07 {
            return Err(ExtensionWriteError::InvalidCtaTag { tag: self.tag });
        }
        if self.payload.len() > MAX_PAYLOAD_LENGTH {
            return Err(ExtensionWriteError::CtaPayloadTooLong {
                length: self.payload.len(),
                maximum: MAX_PAYLOAD_LENGTH,
            });
        }

        let mut encoded = Vec::with_capacity(self.payload.len() + 1);
        encoded.push((self.tag << 5) | self.payload.len() as u8);
        encoded.extend_from_slice(&self.payload);
        Ok(encoded)
    }

    /// Decode this data block into a typed read-only view.
    pub fn view(&self) -> Result<CtaDataBlockView, ExtensionError> {
        match self.tag {
            1 => {
                if self.payload.is_empty() || !self.payload.len().is_multiple_of(3) {
                    return Err(ExtensionError::InvalidAudioDataBlockLength {
                        length: self.payload.len(),
                    });
                }
                let descriptors = self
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
            }
            2 => {
                if self.payload.is_empty() {
                    return Err(ExtensionError::InvalidVideoDataBlockLength { length: 0 });
                }
                let mut modes = Vec::with_capacity(self.payload.len());
                for (index, &code) in self.payload.iter().enumerate() {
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
            }
            3 => self.vendor_specific_view(),
            4 => {
                if self.payload.is_empty() {
                    return Err(ExtensionError::InvalidSpeakerAllocationDataBlockLength {
                        length: 0,
                    });
                }
                let mut raw_mask = [0u8; 3];
                let len = self.payload.len().min(3);
                raw_mask[..len].copy_from_slice(&self.payload[..len]);
                Ok(CtaDataBlockView::SpeakerAllocation(CtaSpeakerAllocation {
                    raw_mask,
                }))
            }
            7 => self.extended_view(),
            tag => Ok(CtaDataBlockView::Unknown {
                tag,
                payload: self.payload.clone(),
            }),
        }
    }

    fn extended_view(&self) -> Result<CtaDataBlockView, ExtensionError> {
        let Some(&extended_tag) = self.payload.first() else {
            return Err(ExtensionError::TruncatedExtendedDataBlock {
                extended_tag: 0,
                length: 0,
                minimum: 1,
            });
        };
        match extended_tag {
            0x00 => {
                if self.payload.len() < 2 {
                    return Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag,
                        length: self.payload.len(),
                        minimum: 2,
                    });
                }
                let b = self.payload[1];
                Ok(CtaDataBlockView::Extended(
                    CtaExtendedDataBlockView::VideoCapability(CtaVideoCapability {
                        selectable_quantization_range_rgb: b & 0x80 != 0,
                        selectable_quantization_range_ycc: b & 0x40 != 0,
                        pt_behavior: (b >> 4) & 0x03,
                        it_behavior: (b >> 2) & 0x03,
                        ce_behavior: b & 0x03,
                    }),
                ))
            }
            0x01 => {
                if self.payload.len() < 4 {
                    return Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag,
                        length: self.payload.len(),
                        minimum: 4,
                    });
                }
                let oui = [self.payload[1], self.payload[2], self.payload[3]];
                let vendor = &self.payload[4..];
                let block = match oui {
                    DOLBY_OUI => {
                        if vendor.is_empty() {
                            return Err(ExtensionError::TruncatedExtendedDataBlock {
                                extended_tag,
                                length: self.payload.len(),
                                minimum: 5,
                            });
                        }
                        match (vendor[0] >> 5) & 0x07 {
                            0 => CtaVendorSpecificVideoBlock::DolbyVision(CtaDolbyVisionVsvdb::V0(
                                decode_dolby_vision_v0(&self.payload)?,
                            )),
                            1 => CtaVendorSpecificVideoBlock::DolbyVision(CtaDolbyVisionVsvdb::V1(
                                decode_dolby_vision_v1(&self.payload)?,
                            )),
                            2 => CtaVendorSpecificVideoBlock::DolbyVision(CtaDolbyVisionVsvdb::V2(
                                decode_dolby_vision_v2(&self.payload)?,
                            )),
                            _ => CtaVendorSpecificVideoBlock::Other {
                                oui,
                                payload: vendor.to_vec(),
                            },
                        }
                    }
                    HDR10_PLUS_OUI => {
                        CtaVendorSpecificVideoBlock::Hdr10Plus(decode_hdr10_plus(&self.payload)?)
                    }
                    _ => CtaVendorSpecificVideoBlock::Other {
                        oui,
                        payload: vendor.to_vec(),
                    },
                };
                Ok(CtaDataBlockView::Extended(
                    CtaExtendedDataBlockView::VendorSpecificVideo(block),
                ))
            }
            0x02 => Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::VesaDisplayDevice(decode_vesa_display_device(
                    &self.payload,
                )?),
            )),
            0x05 => {
                if self.payload.len() < 3 {
                    return Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag,
                        length: self.payload.len(),
                        minimum: 3,
                    });
                }
                let b1 = self.payload[1];
                let b2 = self.payload[2];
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
            }
            0x06 => {
                if self.payload.len() < 3 {
                    return Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag,
                        length: self.payload.len(),
                        minimum: 3,
                    });
                }
                Ok(CtaDataBlockView::Extended(
                    CtaExtendedDataBlockView::HdrStaticMetadata {
                        eotf_flags: self.payload[1],
                        metadata_descriptor_flags: self.payload[2],
                        max_luminance: self.payload.get(3).copied(),
                        max_frame_average_luminance: self.payload.get(4).copied(),
                        min_luminance: self.payload.get(5).copied(),
                        raw: self.payload.clone(),
                    },
                ))
            }
            0x07 => {
                let body = &self.payload[1..];
                let mut entries = Vec::new();
                let mut offset = 0;
                let mut index = 0;
                if body.is_empty() {
                    return Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag,
                        length: self.payload.len(),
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
                        raw: self.payload.clone(),
                    },
                ))
            }
            0x08 => Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::NativeVideoResolution(decode_native_video_resolution(
                    &self.payload,
                )?),
            )),
            0x0D => {
                if self.payload.len() < 2 {
                    return Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag,
                        length: self.payload.len(),
                        minimum: 2,
                    });
                }
                Ok(CtaDataBlockView::Extended(
                    CtaExtendedDataBlockView::VideoFormatPreference(CtaVideoFormatPreference {
                        svrs: self.payload[1..].to_vec(),
                    }),
                ))
            }
            0x0E => {
                if self.payload.len() < 2 {
                    return Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag,
                        length: self.payload.len(),
                        minimum: 2,
                    });
                }
                let mut modes = Vec::with_capacity(self.payload.len() - 1);
                for (index, &code) in self.payload[1..].iter().enumerate() {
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
            }
            0x0F => Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::Y420CapabilityMap {
                    raw: self.payload.clone(),
                },
            )),
            0x11 => {
                if self.payload.len() < 4 {
                    return Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag,
                        length: self.payload.len(),
                        minimum: 4,
                    });
                }
                let oui = [self.payload[1], self.payload[2], self.payload[3]];
                let vendor = &self.payload[4..];
                let block = match oui {
                    DOLBY_OUI => {
                        CtaVendorSpecificAudioBlock::Dolby(decode_dolby_audio(&self.payload)?)
                    }
                    _ => CtaVendorSpecificAudioBlock::Other {
                        oui,
                        payload: vendor.to_vec(),
                    },
                };
                Ok(CtaDataBlockView::Extended(
                    CtaExtendedDataBlockView::VendorSpecificAudio(block),
                ))
            }
            0x12 => Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::HdmiAudio(decode_hdmi_audio(&self.payload)?),
            )),
            0x13 => Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::RoomConfiguration(decode_room_configuration(
                    &self.payload,
                )?),
            )),
            0x14 => Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::SpeakerLocation(decode_speaker_location(&self.payload)?),
            )),
            0x1A => {
                if self.payload.len() < 4 {
                    return Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag,
                        length: self.payload.len(),
                        minimum: 4,
                    });
                }
                let flags = self.payload[1];
                let min_refresh_hz = self.payload[2];
                let max_refresh_hz = self.payload[3];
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
                        raw: self.payload.clone(),
                    }),
                ))
            }
            0x20 => Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::InfoFrameDataBlock(decode_info_frame_data_block(
                    &self.payload,
                )?),
            )),
            0x22 => {
                if self.payload.len() < 22 {
                    return Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag,
                        length: self.payload.len(),
                        minimum: 22,
                    });
                }
                let body = &self.payload[1..];
                let declared_extra = usize::from((body[0] & 0x70) >> 4);
                if body.len() < 21 + declared_extra {
                    return Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag,
                        length: self.payload.len(),
                        minimum: 22 + declared_extra,
                    });
                }
                let extra = body[21..].to_vec();
                if extra.len() > 7 {
                    return Err(ExtensionError::InvalidCtaVtdbLength {
                        extended_tag,
                        length: self.payload.len(),
                        reason: "descriptor tail exceeds 7 bytes",
                    });
                }
                let timing_block = DisplayIdDataBlock {
                    tag: 0x22,
                    revision: 2,
                    payload: body[1..21].to_vec(),
                };
                let mut timings = super::decode_detailed_timings(&timing_block, false)?;
                Ok(CtaDataBlockView::Extended(
                    CtaExtendedDataBlockView::VtdbType7 {
                        timing: timings.remove(0),
                        extra,
                    },
                ))
            }
            0x23 => Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::VtdbType8(decode_vtdb_type8(&self.payload)?),
            )),
            0x2A => {
                let body = &self.payload[1..];
                let Some(&revision) = body.first() else {
                    return Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag,
                        length: self.payload.len(),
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
                        length: self.payload.len(),
                        minimum: 2 + size,
                    });
                }
                if !(body.len() - 1).is_multiple_of(size) {
                    return Err(ExtensionError::InvalidCtaVtdbLength {
                        extended_tag,
                        length: self.payload.len(),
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
                        timings: super::decode_type_x_timings(&timing_block)?,
                    },
                ))
            }
            0x78 => {
                if self.payload.len() < 2 {
                    return Err(ExtensionError::TruncatedExtendedDataBlock {
                        extended_tag,
                        length: self.payload.len(),
                        minimum: 2,
                    });
                }
                Ok(CtaDataBlockView::Extended(
                    CtaExtendedDataBlockView::HdmiForumEeodb(CtaHdmiForumEeodb {
                        extension_count: self.payload[1],
                        raw: self.payload.clone(),
                    }),
                ))
            }
            0x79 => Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::HdmiForumSinkCapability(
                    decode_hdmi_forum_sink_capability(&self.payload)?,
                ),
            )),
            0x7A => Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::HdmiForumSbtm(decode_hdmi_forum_sbtm(&self.payload)?),
            )),
            extended_tag => Ok(CtaDataBlockView::Extended(
                CtaExtendedDataBlockView::Unknown {
                    extended_tag,
                    payload: self.payload[1..].to_vec(),
                },
            )),
        }
    }

    fn vendor_specific_view(&self) -> Result<CtaDataBlockView, ExtensionError> {
        if self.payload.len() < 3 {
            return Err(ExtensionError::TruncatedVendorSpecificDataBlock {
                length: self.payload.len(),
            });
        }
        let oui = [self.payload[0], self.payload[1], self.payload[2]];
        match oui {
            // HDMI 1.4b OUI: 0x000C03 (Little-Endian: 0x03, 0x0C, 0x00)
            [0x03, 0x0C, 0x00] => {
                let physical_address = if self.payload.len() >= 5 {
                    [self.payload[3], self.payload[4]]
                } else {
                    [0, 0]
                };
                let deep_color_flags = self.payload.get(5).copied().unwrap_or(0);
                let max_tmds_clock_mhz = self
                    .payload
                    .get(6)
                    .copied()
                    .filter(|&b| b != 0)
                    .map(|b| b as u16 * 5);
                let feature_flags = self.payload.get(7).copied().unwrap_or(0);
                Ok(CtaDataBlockView::VendorSpecific(
                    CtaVendorSpecificBlock::Hdmi14b {
                        physical_address,
                        max_tmds_clock_mhz,
                        deep_color_flags,
                        feature_flags,
                        raw: self.payload.clone(),
                    },
                ))
            }
            // HDMI Forum OUI: 0xC45DD8 (Little-Endian: 0xD8, 0x5D, 0xC4)
            [0xD8, 0x5D, 0xC4] => {
                let data = &self.payload[3..];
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
                        raw: self.payload.clone(),
                    },
                ))
            }
            // AMD FreeSync OUI: 0x00001A (Little-Endian: 0x1A, 0x00, 0x00)
            [0x1A, 0x00, 0x00] => {
                let data = &self.payload[3..];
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
                        raw: self.payload.clone(),
                    },
                ))
            }
            // Dolby Vision OUI: 0x00D046 (Little-Endian: 0x46, 0xD0, 0x00)
            [0x46, 0xD0, 0x00] => {
                let version = self.payload.get(3).copied().unwrap_or(0);
                Ok(CtaDataBlockView::VendorSpecific(
                    CtaVendorSpecificBlock::DolbyVision {
                        version,
                        raw: self.payload.clone(),
                    },
                ))
            }
            _ => Ok(CtaDataBlockView::VendorSpecific(
                CtaVendorSpecificBlock::Other {
                    oui,
                    payload: self.payload[3..].to_vec(),
                },
            )),
        }
    }
}

/// A parsed-once view of the CTA-861 data blocks in one extension block.
///
/// Creating a scan validates the CTA tag, DTD offset, and data-block
/// collection once and parses the block list. Typed views are decoded on
/// demand through [`Self::views`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaDataBlockScan {
    blocks: Vec<CtaDataBlock>,
}

impl CtaDataBlockScan {
    pub(super) fn new(blocks: Vec<CtaDataBlock>) -> Self {
        Self { blocks }
    }

    /// Raw parsed CTA-861 data blocks in source order.
    #[must_use]
    pub fn blocks(&self) -> &[CtaDataBlock] {
        &self.blocks
    }

    /// Decode typed views for every data block matching `kind`.
    ///
    /// Only blocks matching `kind`'s raw tag (and extended tag, for extended
    /// kinds) are decoded, so a malformed block of another kind is skipped
    /// rather than failing the query. A malformed matching block returns its
    /// decode error. Source order and duplicate blocks are preserved.
    pub fn views(&self, kind: CtaDataBlockKind) -> Result<Vec<CtaDataBlockView>, ExtensionError> {
        let mut views = Vec::new();
        for block in &self.blocks {
            if !kind.matches_block(block) {
                continue;
            }
            views.push(block.view()?);
        }
        Ok(views)
    }
}
