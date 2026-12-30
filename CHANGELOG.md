# Changelog

All notable changes to `edid-seria` are documented here.

## [Unreleased]

## [0.8.0] - 2026-12-30

### Added

- Typed extension scan seams: `EdidBlock::display_id_scan()` and
  `EdidBlock::cta_scan()` parse an extension's data-block list once into
  `DisplayIdDataBlockScan` / `CtaDataBlockScan`; `blocks()` exposes the parsed
  raw blocks and `views(kind)` decodes typed views on demand for a
  `DisplayIdDataBlockKind` / `CtaDataBlockKind`. Each kind owns its raw tag set
  (including 1.x/2.x aliases), so malformed blocks of other kinds do not
  poison a query, and source order and duplicates are preserved.
- `DisplayIdDataBlockKind::ALL` and `CtaDataBlockKind::ALL` list every modeled
  data-block kind in declaration order.
- CTA-861 VESA Display Device Data Block typed view (extended tag `0x02`):
  `CtaVesaDisplayDevice` with interface type/version, content protection,
  clock limits, native pixel format, orientation/rotation/scan flags,
  sub-pixel layout, pixel pitch, dithering/audio/delay/frame-rate fields,
  primary color depth, up to three additional primary chromaticities, response
  time, overscan, and a typed encoder.
- CTA-861 Native Video Resolution Data Block typed view (extended tag `0x08`):
  `CtaNativeVideoResolution` with the Short Video Reference classifier,
  optional image-size fields in millimetres or 0.1 mm units, and an encoder
  preserving reserved flags and trailing bytes.
- DisplayID Type VIII VTDB support inside CTA-861 extensions (extended tag
  `0x23`): `CtaVtdbType8` decodes one- and two-byte DMT/CTA VIC/HDMI VIC
  timing codes, YCbCr 4:2:0 support, and a typed encoder.
- HDMI Forum Source-Based Tone Mapping Data Block typed view (extended tag
  `0x7A`): `CtaHdmiForumSbtm` with version, General RDM support, optional
  D-RDM fields (HGIG D-RDM selection, MaxRGB, explicit/BT.709/ST 2113/BT.2020
  gamut, optional chromaticities and brightness tone-mapping points), helper
  conversions to cd/m², and a typed encoder.
- CTA-861 Room Configuration Data Block typed view (extended tag `0x13`):
  `CtaRoomConfiguration` with flags, speaker presence mask, optional maximum
  coordinates, optional signed fixed-point display position, and an encoder
  preserving trailing bytes.
- CTA-861 Speaker Location Data Block typed view (extended tag `0x14`):
  `CtaSpeakerLocationDataBlock` with `CtaSpeakerLocation` descriptors and
  optional `CtaSpeakerCoordinates`, and a typed encoder.
- DisplayID Product Serial Number (`0x0A`) and General Purpose ASCII String
  (`0x0B`) Data Blocks: `DisplayIdStringBlock` preserves raw string bytes with
  UTF-8/lossy helpers, and typed views and encoders.
- DisplayID Stereo Display Interface Data Blocks (`0x10` in 1.x, `0x27` in
  2.x): `DisplayIdStereoInterface` decodes the timing scope, field-sequential,
  side-by-side, pixel-interleaved, dual-interface, multi-view, stacked-frame,
  proprietary, and reserved stereo methods, plus listed timing-code groups
  (`DisplayIdStereoTimingCodeGroup`), with a typed encoder.
- CTA-861 Video Format Preference Data Block typed view (extended tag `0x0D`):
  `CtaVideoFormatPreference` with the Short Video Reference list, a
  `CtaVideoFormatPreferenceReference` classifier for VIC/DTD/reserved SVRs,
  and a verbatim encoder.
- CTA-861 HDMI Audio Data Block typed view (extended tag `0x12`):
  `CtaHdmiAudio` with maximum stream count, MS NonMixed, 3D audio descriptors
  (up to 32 channels), the optional 3D speaker allocation and channel layout
  (`CtaHdmiAudio3dSpeakerAllocation` / `CtaHdmiAudio3dLayout`), and an encoder
  preserving reserved bits and trailing bytes.
- Real-hardware fixtures for a Video Format Preference Data Block (Philips
  PHL0000) and an HDMI Audio Data Block (TCL TCL5655).
- CTA-861 InfoFrame Data Block typed view (extended tag `0x20`):
  `CtaInfoFrameDataBlock` / `CtaInfoFrameEntry` with the VSIF count,
  optional header bytes, InfoFrame entries (Vendor-Specific entries carry
  their OUI), and an encoder that preserves reserved header bits.
- HDMI Forum Sink Capability Data Block typed view (extended tag `0x79`):
  `CtaHdmiForumSinkCapability` with version, TMDS character rate, SCDC
  flags, FRL/Deep Color 4:2:0 flags, VRR/ALLM gaming flags, VRR range, and
  DSC fields, plus an encoder preserving reserved bytes and trailing bytes.
- Real-hardware fixtures for an InfoFrame Data Block (Hitachi HEC0000) and
  an HDMI Forum Sink Capability Data Block (Vizio VIZ1044).
- CTA-861 Vendor-Specific Audio Data Blocks (extended tag `0x11`):
  `CtaVendorSpecificAudioBlock` with a verbatim OUI/payload fallback, typed
  Dolby Audio VSADB fields (version, headphone/height/surround/center zone
  flags, Dolby MAT 48 kHz-only flag), and typed encoders that preserve
  reserved bits and trailing vendor bytes.
- HDMI Forum EDID Extension Override Data Block typed view (extended tag
  `0x78`): `CtaHdmiForumEeodb` with the extension-count override and raw
  payload, plus an encoder that preserves trailing bytes.
- Real-hardware fixture for a Dolby Audio VSADB (Denon DON0046); the
  existing Mi XMI27B4 fixture now asserts its typed EEODB view.
- DisplayID Brightness Luminance Range Data Blocks (tag `0x2E`):
  `DisplayIdBrightnessLuminanceRange` with the three IEEE 754 binary16
  luminance fields, cd/m² conversion helpers, and a typed encoder.
  The Samsung SDC4206 fixture now asserts its `0x2E` block.
- DisplayID Color Characteristics Data Blocks (tag `0x02`):
  `DisplayIdColorCharacteristics` with the CIE 1931/1976 flag, associated
  transfer-characteristics identifier, temporal/spatial flag, standard color
  space or explicit 12-bit primary coordinates, and white points; and a typed
  encoder that preserves trailing payload bytes. The ASUS AUS25B5 fixture now
  asserts its `0x02` block.
- CTA-861 Vendor-Specific Video Data Blocks (extended tag `0x01`):
  `CtaVendorSpecificVideoBlock` with a verbatim OUI/payload fallback, typed
  Dolby Vision VSVDB versions 0-2 (HDR flags, primaries, PQ/luminance ranges,
  DM version) and HDR10+ VSVDB fields, and typed encoders that preserve
  trailing vendor bytes.
- Real-hardware fixtures for Dolby Vision VSVDB versions 0, 1, and 2
  (Vizio VIZ1018, Goldstar GSM0001, Dell DELA246); the existing Samsung
  SAME035 fixture now asserts its HDR10+ VSVDB fields.

### Fixed

- DisplayID 1.x Display Parameters blocks (tag `0x01`) now decode the
  legacy 12-byte layout as `DisplayIdDisplayParameters1x` through the
  `DisplayParameters1x` view and preserve it on encode, instead of
  requiring the 29-byte 2.0 layout used by tag `0x21`.
- CTA Colorimetry byte 2 no longer loses its upper flags: `md_flags` now
  keeps the full byte (Default/sRGB/ICtCp/ST2113RGB and reserved bits), with
  `supports_*` helpers, so typed round-trips match real hardware blocks.

### Changed

- The high-level serializer now shares one timing resolver and one
  placement/finalize pipeline across compatibility, strict, and extended
  entry points. Strict serialization normalizes extension-count bytes, and
  extended `BaseOnly` now honors `preserve_existing_extensions` and
  `max_blocks` consistently with the other policies.
- Data-block representability limits are now enforced only at writer
  boundaries: a private `extensions::write` seam owns CTA tag, payload, and
  collection limits plus DisplayID standalone-header and collection-payload
  limits. Typed view encoders emit raw blocks without re-checking wire limits.
- The HDMI Forum EEODB extension-count override rule (effective-count
  derivation, override detection, and count synchronization) now lives in one
  private owner shared by EDID parsing, validation, extension mutation, and
  both serializers.
- DisplayID and CTA block decoding and encoding now dispatch through one
  private codec entry per data-block kind that owns its tag set, canonical tag
  choice, decoder, and encoder.
- `Edid::display_capabilities()` now scans each DisplayID and CTA extension
  once through the typed scan seam instead of re-parsing the block list for
  each per-block accessor.

### Removed

- Removed the 39 `EdidBlock::display_id_*` / `EdidBlock::cta_*` per-block
  collection accessors (breaking): use `display_id_scan()` / `cta_scan()` with
  `views(kind)` and a `DisplayIdDataBlockKind` / `CtaDataBlockKind` instead.
  Raw `display_id_data_blocks()` / `cta_data_blocks()` remain available.

## [0.7.0] - 2026-12-29

### Added

- DisplayID vendor-specific data blocks (tag `0x7E` in 2.0, tag `0x7F` in
  1.x): `DisplayIdVendorSpecific` with the block revision, verbatim OUI
  bytes, and vendor payload; the `VendorSpecific` data-block view, the
  `display_id_vendor_specific` accessor, and a typed encoder that preserves
  the original tag, revision, OUI, and payload bytes.
- Real-hardware corpus fixture from an Apple display covering both
  vendor-specific tags, VESA and Apple OUIs, and the reversed Apple OUI
  ordering found in most 1.x samples.
- DisplayID Display Device Data Block (tag `0x0C`):
  `DisplayIdDisplayDeviceData` with typed technology, operating mode,
  orientation/rotation/scan fields, sub-pixel layout, native pixel format,
  pitch, color depth, and response time; the `DisplayDeviceData` view, the
  `display_id_display_device_data` accessor, and a typed encoder. Reserved
  technology, operating-mode, and sub-pixel codes are preserved verbatim.
- DisplayID Interface Power Sequencing Data Block (tag `0x0D`):
  `DisplayIdInterfacePowerSequencing` with T1-T6 range/minimum units and
  microsecond helpers, the `InterfacePowerSequencing` view, the
  `display_id_interface_power_sequencing` accessor, and a typed encoder with
  field-range validation.
- DisplayID Transfer Characteristics Data Block (tag `0x0E`):
  `DisplayIdTransferCharacteristics` with the block identifier, white/individual
  flags, and sampled or four-parameter curves; the `TransferCharacteristics`
  view, the `display_id_transfer_characteristics` accessor, and a typed encoder
  that validates curve shape and gamma ranges.
- DisplayID 1.x Display Interface Data Block (tag `0x0F`):
  `DisplayIdDisplayInterface` with interface type/subtype, link count, standard
  version, RGB/YCbCr bit-depth flags, content protection, and spread spectrum;
  the `DisplayInterface` view, the `display_id_display_interfaces` accessor,
  and a typed encoder that preserves LVDS/PDI bytes and remaining raw bits.

### Fixed

- DisplayID tag `0x0F` no longer decodes as the 2.0 Display Interface Features
  block (`0x26`), and the features encoder no longer accepts tag `0x0F`. The
  two tags have different payload layouts; `0x0F` now uses its own typed view.

## [0.6.0] - 2026-12-10

### Added

- DisplayID CTA-861 VIC presence bitmaps (tag `0x08`):
  `DisplayIdCtaVicTimings` with `vics`/`supports`/`from_vics`, the
  `CtaVicTimings` data-block view, the `display_id_cta_vic_timings` accessor,
  VIC capability aggregation as enumerated CTA timings, and a typed encoder
  that preserves payload bytes beyond the eight-byte bitmap.
- Typed base-block input and feature decoding:
  `EdidBlock::video_input_definition` and `EdidBlock::feature_support`,
  covering EDID 1.4 digital bit depth/interface codes, EDID 1.2/1.3 DFP 1.x
  compatibility, analog signal level and sync flags, and revision-aware
  feature bits (DPMS, display type vs. YCbCr format flags, sRGB, preferred
  timing, GTF/continuous frequency).
- DisplayID VESA DMT Standard Timing bitmaps (tag `0x07`):
  `DisplayIdVesaDmtTimings` with `ids`/`supports`/`from_ids`, the
  `VesaDmtTimings` data-block view, the `display_id_vesa_dmt_timings`
  accessor, DMT-ID capability aggregation as enumerated timings, and a typed
  encoder that preserves payload bytes beyond the ten-byte bitmap.

## [0.5.0] - 2026-12-09

### Added

- Real-hardware regression corpus (`tests/fixtures`,
  `tests/real_hardware_corpus.rs`) with eight EDID sequences captured from
  real displays: seven from the linuxhw/EDID collection plus one local panel,
  covering DisplayID 1.2/1.3 Type I, DisplayID 2.0 Type VII, dynamic timing
  ranges, Adaptive Sync, HDMI Forum override counts, and raw-preserved
  unmodeled blocks.
- HDMI Forum EDID Extension Override Data Block support:
  `EdidBlock::cta_hdmi_forum_extension_count`, validation that honours the
  override (first data block of a CTA-861-H Block 1 only), count
  synchronisation when extensions are inserted or removed, and support in the
  resolution serializers.
- CVT-RB3 timing computation: `TimingFormula::CVTRB3`, `CvtRb3Options`, and
  `compute_cvt_rb3`, including the 80-200 pixel horizontal-blanking range,
  300-920 µs vertical-blanking range, early-vsync placement, and
  edid-decode-compatible clamping.
- DisplayID Type X formula-based timings (tag `0x2A`):
  `DisplayIdTypeXTiming`, the `TypeXTiming` data-block view, the
  `display_id_type_x_timings` accessor, capability aggregation, a typed
  encoder, and expansion through CVT-RB, CVT-RB2 (including the 1000/1001
  variant), and CVT-RB3.
- CTA DisplayID Type VII and Type X Video Timing Data Blocks (extended tags
  `0x22`/`0x2A`): `CtaExtendedDataBlockView::VtdbType7`/`VtdbTypeX`,
  `cta_vtdb_type7_timings`/`cta_vtdb_type_x_timings`, typed encoders, and
  capability aggregation.
- DisplayID Adaptive Sync (tag `0x2B`):
  `DisplayIdAdaptiveSyncDescriptor`, the `AdaptiveSync` data-block view,
  `display_id_adaptive_sync_descriptors`, VRR-range aggregation, and a typed
  encoder that preserves the reserved descriptor tail.
- DisplayID ContainerID (tag `0x29`): `DisplayIdContainerId`, the
  `ContainerId` data-block view, `display_id_container_ids`, and an exact
  16-byte typed encoder.

### Fixed

- DisplayID data-block parsing treats a zero-length Product Identification
  header as the start of trailing padding, so padded real-world extensions no
  longer produce spurious zero-tag blocks or false truncation errors (5,902 of
  the 143,301 EDIDs scanned in the linuxhw/EDID collection).
- HDMI Forum VSDB fields after the FRL byte were read and written one byte too
  late. VRR ranges and DSC fields now follow the HDMI 2.1 layout (a real
  48-160 Hz HF-VSDB previously decoded as 32-707 Hz).
- AMD FreeSync VSDB flags, minimum, and maximum refresh rates used shifted
  offsets; version 3 blocks now read the 10-bit maximum refresh rate.
- CVT and CVT-RB minimum vertical back porches now use 7 lines as specified;
  the previous 6-line value could shorten the vertical blanking at very low
  refresh rates.

### Changed

- `CtaVendorSpecificBlock::AmdFreeSync::max_refresh_hz` is now `Option<u16>`
  so version 3 blocks can express rates above 255 Hz.
- `TimingFormula` gained the `CVTRB3` variant.

## [0.4.0] - 2026-12-09

### Added

- DisplayID: typed Type II (`0x04`) compressed timings, Type III (`0x05`)
  short CVT timings (with aspect-derived height and CVT expansion), Type V
  (`0x11`) short timings with reserved bytes preserved verbatim, and Type VI
  (`0x13`) detailed timings including the optional 17-byte aspect/size
  segment. Layouts follow edid-decode cross-checked against independent
  implementations; previously these tags fell through to the raw `Unknown`
  view.
- `DisplayCapabilities` aggregation and `EdidBlock` accessors
  (`display_id_type2_timings`, `display_id_type3_timings`,
  `display_id_type5_timings`, `display_id_type6_timings`) for the new timing
  types.

### Fixed

- Typed DisplayID accessors now skip blocks of unrelated tags before decoding,
  so a malformed Type II/III/V/VI block only makes its own accessor fail
  instead of poisoning every `display_id_*` query and the aggregated
  capabilities of the same extension.

## [0.3.0] - 2026-09-08

### Added

- CTA-861: YCbCr 4:2:0 Video Data Block and Capability Map typed views with
  `CtaY420Support` aggregation of capability-map indices back to VICs.
- CTA-861: typed Adaptive-Sync view and encoder exposing refresh range and
  capability flags while preserving the raw tail.
- CTA-861: HDMI Forum VSDB enhancements for FRL, VRR, ALLM, QMS/QMS-TFR, FVA,
  and DSC, interpreted strictly by presence and payload length.
- CTA-861: semantic audio descriptor accessors with a `CtaAudioFormat` enum and
  exact LPCM sample sizes for partial bit patterns.
- CTA-861: dynamic HDR metadata data block (`CtaHdrDynamicMetadataEntry`).
- DisplayID: dynamic video timing range limits for 1.x (`0x09`) and 2.x
  (`0x25`) layouts, separated by revision.
- DisplayID: interface features, product identification fields, tiled display
  topology, and Type VIII enumerated / Type IX formula timings.
- DisplayID: completion of detailed-timing fidelity (aspect, interlace, stereo,
  and byte-3 flags) with a revision-aware `to_data_block_with_tag` encoder that
  preserves `ycbcr420` semantics.
- DisplayID: canonicalization ordering policy (`DisplayIdOrdering`) that is
  deterministic, with a preserve-order no-op mode.
- A unified read-only `DisplayCapabilities` aggregation layer spanning Base,
  CTA, and DisplayID timings, color, HDR, audio, VRR, interface, and identity,
  with source tracking and VRR conflict reporting.
- Real-hardware corpus and malformed-input checks, and an extended no-panic
  parser regression that drives structurally valid random multi-block EDIDs
  through the full CTA/DisplayID type-dispatch and encoder paths.

### Changed

- License re-licensed to the Unlicense (previously MIT OR Apache-2.0).

### Compatibility

- CTA and DisplayID typed views keep their raw tails where representable;
  unrepresentable edits are rejected rather than silently dropped. The typed
  encoders emit canonical tags and normalize the encoded data-block revision
  to zero; callers needing exact payload preservation should use the raw APIs.
- DisplayID canonicalization remains an explicit, opt-in policy; no implicit
  canonical ordering is applied.

## [0.2.0] - 2026-08-29

### Changed

- Documented the serialization boundary: `Edid::to_bytes()` remains an
  unchecked compatibility serializer, while `Edid::to_bytes_checked()` is the
  validated publishing path and returns no partial output on failure.
- Documented the current lossless/raw-preservation contract, the limits of
  canonicalization, and the distinction between raw and typed extension APIs.
- Expanded the parser fuzz target with checked-output reparse/stability oracles,
  CTA typed-view encoding, raw DisplayID encoding, and extension lifecycle
  operations available in the current API.
- CI now builds and smoke-runs the fuzz target and verifies package file/source
  coverage without assuming that fuzz tooling exists on every platform runner.

### API boundaries

- CTA typed views can be encoded through `CtaDataBlockView::to_data_block()`;
  unknown and reserved payloads should use raw `CtaDataBlock` values. DisplayID
  typed views also provide `to_data_block()` and
  `to_data_block_with_tag()`. These encoders emit canonical tags and normalize
  the encoded data-block revision to zero. Embedded CTA typed encoding
  normalizes each nested typed block; representable raw tails are preserved by
  the nested CTA encoder, while unsupported or non-representable tails may be
  rejected rather than silently treated as lossless.
- CTA header/DTD mutation and broader canonicalization policy controls remain
  available only through their existing checked/raw boundaries; typed
  DisplayID editing is no longer inspection-only.
- The crate's MSRV is Rust 1.95 (edition 2024). Public enums are part of the
  API surface: adding variants can make downstream exhaustive `match`
  expressions fail to compile. `ExtensionError` and `ExtensionWriteError` are
  `#[non_exhaustive]`; callers must use a wildcard arm when matching them.

## [0.1.0] - 2026-08-26

### Added

- Strict EDID parsing and checked complete-sequence serialization with
  structured errors, extension-count validation, and checksum validation.
- Base-block detailed timing, metadata, descriptor, modeline, and hex helpers,
  including compatibility and checked serialization APIs.
- Raw CTA-861 and DisplayID extension constructors and replacement APIs with
  automatic bounds, offsets, payload lengths, and checksums.
- CTA typed data-block encoders for the modeled video, audio, speaker,
  extended, and vendor-specific views, with representable raw-tail
  preservation and rejection of unrepresentable edits.
- Extension lifecycle operations for insertion, replacement, and removal.

### Compatibility

- `Edid::to_bytes()` preserves its unchecked compatibility semantics and emits
  the bytes currently stored in the public block fields. Use
  `Edid::to_bytes_checked()` before publishing or writing externally supplied
  state.
- Raw/unknown data is preserved where the raw API carries it, but this release
  does not promise canonical ordering or byte-for-byte output after a typed
  view is edited.

[Unreleased]: https://github.com/kouhe3/edid-seria/compare/v0.8.0...HEAD
[0.8.0]: https://github.com/kouhe3/edid-seria/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/kouhe3/edid-seria/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/kouhe3/edid-seria/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/kouhe3/edid-seria/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/kouhe3/edid-seria/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/kouhe3/edid-seria/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/kouhe3/edid-seria/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/kouhe3/edid-seria/releases/tag/v0.1.0
