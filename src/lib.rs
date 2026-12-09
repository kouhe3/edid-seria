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
    CtaDataBlockView, CtaExtendedDataBlockView, CtaHdrDynamicMetadataEntry, CtaHeader,
    CtaSpeakerAllocation, CtaVendorSpecificBlock, CtaVideoCapability, CtaVideoMode, CtaY420Support,
    DisplayIdAdaptiveSyncDescriptor, DisplayIdAspectRatio, DisplayIdContainerId,
    DisplayIdDataBlock, DisplayIdDataBlockView, DisplayIdDetailedTiming,
    DisplayIdDisplayParameters, DisplayIdDynamicVideoTimingRange, DisplayIdEnumeratedTiming,
    DisplayIdFormulaTiming, DisplayIdHeader, DisplayIdInterfaceFeatures, DisplayIdOrdering,
    DisplayIdProductIdentification, DisplayIdStereo3d, DisplayIdTiledDisplayTopology,
    DisplayIdType2Timing, DisplayIdType3Timing, DisplayIdType5Timing, DisplayIdType6SizeInfo,
    DisplayIdType6Timing, DisplayIdTypeXTiming, DisplayIdVideoTimingRangeLimits, ExtensionError,
    ExtensionKind, ExtensionWriteError,
};
pub use metadata::{
    AdditionalColorPoint, BaseMetadata, ChromaticityCoordinates, ChromaticityPoint,
    ColorManagementDescriptor, Cvt3ByteTimingEntry, CvtAspectRatio, CvtPreferredRate,
    CvtRangeSupport, CvtSupportedRates, EstablishedTiming, EstablishedTiming3, EstablishedTimings,
    EstablishedTimings3, MonitorDescriptor, RangeLimitsExtension, SecondaryGtfParameters,
    StandardTiming, StandardTimingAspectRatio, StandardTimingEntry,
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
