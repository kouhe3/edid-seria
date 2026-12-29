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
