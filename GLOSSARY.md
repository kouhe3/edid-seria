# edid-seria

edid-seria reads and writes EDID data: the base block, CTA-861 extensions, and DisplayID extensions.

## Language

**Base block**:
The mandatory first 128-byte block of an EDID sequence, carrying detailed timing descriptors and monitor descriptors.
_Avoid_: primary block, EDID header block

**Extension block**:
A 128-byte block after the **base block**, carrying a CTA-861 extension, a DisplayID extension, or an unknown extension.
_Avoid_: extension section, secondary block

**CTA data block**:
A data block inside a CTA-861 **extension block**, identified by its tag; extended CTA data blocks carry an additional extended tag.
_Avoid_: CEA block, CTA section

**DisplayID data block**:
A data block inside a DisplayID **extension block**, identified by its tag and revision.
_Avoid_: DisplayID section, DID block

**Data block kind**:
The specification category of a data block, such as a DisplayID Type II timing block or a CTA Video Format Preference block, established from its raw tag fields.
_Avoid_: block type, block category

**Typed view**:
The decoded, read-only representation of a data block, named by its **data block kind**, exposing its known fields while preserving unknown bytes.
_Avoid_: parsed block, view model

**Data block scan**:
The parsed-once collection of data blocks in one **extension block**, from which **typed views** of a requested **data block kind** are decoded on demand.
_Avoid_: block stream, block iterator

**Block codec**:
The per-**data block kind** rules that own its raw tag set (including 1.x/2.x aliases), canonical tag choice, decoder, and encoder.
_Avoid_: codec table, dispatch table

**Canonical tag**:
The raw tag a **block codec** selects when encoding a **typed view** without an explicit tag choice.
_Avoid_: default tag, preferred tag

**Extension count override**:
The HDMI Forum EEODB rule where a leading `0x78` extended data block in the first **extension block** supplies the effective extension count instead of the **base block**'s extension-count byte (which is written as `1` while the override is present).
_Avoid_: EEODB count hack, override flag

**Block representability**:
Whether a data block and its collection fit their wire fields: CTA tag, payload, and collection limits, or DisplayID's standalone header payload and extension-collection payload limits. Established only when a raw block is encoded or enters an extension collection writer, not when a typed view is encoded.
_Avoid_: block validity, limit check

**Timing placement**:
Allocation of computed timings across **base block** DTD slots and, under an extension policy, generated CTA-861 or DisplayID **extension block**s before extension-count synchronization and checksum repair.
_Avoid_: layout pass, overflow logic
