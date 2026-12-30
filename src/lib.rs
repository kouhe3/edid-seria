//! EDID parsing and serialization.

#![deny(unsafe_code)]
#![warn(missing_docs)]
//!
//! Platform-independent core: detailed timing model, CVT computation,
//! EDID base-block read/write, and the resolution → EDID serialization
//! pipeline.
//!
//! No OS dependencies; the registry and elevation glue lives in `cru-rs`.

pub mod builder;
pub mod capabilities;
pub mod edid;
pub mod error;
mod extension_count;
pub mod extensions;
pub mod metadata;
pub mod serialize;
pub use builder::{BaseBlockBuilder, BaseBlockError, TimingPlacement};
pub mod timing;
pub use capabilities::{
    AudioSource, CapabilitySource, DisplayCapabilities, DisplayTiming, InterfaceSource,
    TimingSource, VrrRange,
};
pub use edid::{
    DecodedDtd, DtdFlags, EDID_BLOCK_SIZE, Edid, EdidBlock, MAX_EDID_BLOCKS, MAX_EDID_BYTES,
};
pub use error::{
    DescriptorError, DtdError, DtdField, EdidError, HexError, MetadataError, MetadataWriteError,
    ModelineError, SerializeError,
};
pub use extensions::{
    CtaAdaptiveSync, CtaAudioDescriptor, CtaAudioFormat, CtaColorimetry, CtaDataBlock,
    CtaDataBlockKind, CtaDataBlockScan, CtaDataBlockView, CtaDolbyAudio,
    CtaDolbyVisionChromaticity, CtaDolbyVisionDeepColor, CtaDolbyVisionInterface, CtaDolbyVisionV0,
    CtaDolbyVisionV1, CtaDolbyVisionV2, CtaDolbyVisionVsvdb, CtaExtendedDataBlockView,
    CtaHdmiAudio, CtaHdmiAudio3dLayout, CtaHdmiAudio3dSpeakerAllocation, CtaHdmiForumEeodb,
    CtaHdmiForumSbtm, CtaHdmiForumSinkCapability, CtaHdr10PlusVsvdb, CtaHdrDynamicMetadataEntry,
    CtaHeader, CtaInfoFrameDataBlock, CtaInfoFrameEntry, CtaNativeVideoResolution,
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
    DisplayIdAdaptiveSyncDescriptor, DisplayIdAnalogInterfaceType, DisplayIdAspectRatio,
    DisplayIdBrightnessLuminanceRange, DisplayIdColorCharacteristics, DisplayIdColorPoint,
    DisplayIdColorPrimaries, DisplayIdColorSpace, DisplayIdContainerId, DisplayIdContentProtection,
    DisplayIdCtaVicTimings, DisplayIdDataBlock, DisplayIdDataBlockKind, DisplayIdDataBlockScan,
    DisplayIdDataBlockView, DisplayIdDefaultOrientation, DisplayIdDetailedTiming,
    DisplayIdDeviceTechnology, DisplayIdDisplayDeviceData, DisplayIdDisplayInterface,
    DisplayIdDisplayParameters, DisplayIdDisplayParameters1x, DisplayIdDynamicVideoTimingRange,
    DisplayIdEnumeratedTiming, DisplayIdFormulaTiming, DisplayIdHeader, DisplayIdInterfaceFeatures,
    DisplayIdInterfacePowerSequencing, DisplayIdInterfaceType, DisplayIdOperatingMode,
    DisplayIdOrdering, DisplayIdProductIdentification, DisplayIdRotationCapability,
    DisplayIdScanDirection, DisplayIdSpreadSpectrum, DisplayIdStereo3d, DisplayIdStereoInterface,
    DisplayIdStereoMethod, DisplayIdStereoMirroring, DisplayIdStereoTimingCodeGroup,
    DisplayIdStereoTimingScope, DisplayIdStringBlock, DisplayIdSubpixelLayout,
    DisplayIdTiledDisplayTopology, DisplayIdTransferCharacteristics, DisplayIdTransferCurve,
    DisplayIdType2Timing, DisplayIdType3Timing, DisplayIdType5Timing, DisplayIdType6SizeInfo,
    DisplayIdType6Timing, DisplayIdTypeXTiming, DisplayIdVendorSpecific, DisplayIdVesaDmtTimings,
    DisplayIdVideoTimingRangeLimits, DisplayIdZeroPixelLocation, ExtensionError, ExtensionKind,
    ExtensionWriteError,
};
pub use metadata::{
    AdditionalColorPoint, AnalogInputDefinition, AnalogSignalLevel, BaseMetadata,
    ChromaticityCoordinates, ChromaticityPoint, ColorManagementDescriptor, Cvt3ByteTimingEntry,
    CvtAspectRatio, CvtPreferredRate, CvtRangeSupport, CvtSupportedRates, DigitalBitDepth,
    DigitalInputDefinition, DigitalInterface, DisplayType, EstablishedTiming, EstablishedTiming3,
    EstablishedTimings, EstablishedTimings3, FeatureColorSupport, FeatureSupport,
    MonitorDescriptor, RangeLimitsExtension, SecondaryGtfParameters, StandardTiming,
    StandardTimingAspectRatio, StandardTimingEntry, VideoInputDefinition,
};
pub use serialize::{
    ExtensionPolicy, ResolutionSpec, SerializeOptions, SerializedEdid, TimingKind,
    serialize_resolutions, serialize_resolutions_checked, serialize_resolutions_extended,
    serialize_timings, serialize_timings_extended,
};
pub use timing::{
    CvtRb3Options, DetailedTiming, TimingFormula, all_presets, compute_cvt, compute_cvt_rb3,
    dtd_fits, validate_dtd,
};
