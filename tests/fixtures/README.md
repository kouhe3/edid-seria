# Real-hardware EDID fixtures

Raw EDID byte sequences captured from real displays, used by
`tests/real_hardware_corpus.rs` to lock parser and capability behaviour to
hardware rather than hand-built samples.

## Provenance

| File | Display | Source |
|---|---|---|
| `local-boe-boe0a2d.bin` | Internal laptop panel, BOE product code `0x0A2D`, EDID 1.4 + DisplayID 1.2 with one Type I detailed timing (2560x1440) | Collected from this workstation's Windows registry (`HKLM\SYSTEM\CurrentControlSet\Enum\DISPLAY`, 2026-12-09). Serial field is zero and no product-name descriptor is present. |
| `linuxhw-mi-xmi27b4-47e309ecf78b.bin` | Mi Monitor, manufacturer `XMI`, model 10164 | [`Digital/Mi/XMI27B4/47E309ECF78B`](https://github.com/linuxhw/EDID/blob/master/Digital/Mi/XMI27B4/47E309ECF78B). Base EDID 1.3 with two CTA-861 extensions; the HDMI Forum EEODB typed view declares the real count `2` while the base count remains the legacy `1`. Carries DisplayID Type VII/X timing blocks inside CTA (extended tags `0x22`/`0x2A`) and HF/AMD VRR ranges of 48-160 Hz. The published dump repeats the 384-byte EDID twice; only one complete sequence is stored here. |
| `linuxhw-sdc4206-d31d4b48498f.bin` | Samsung `SDC4206` panel | [`Digital/Samsung/SDC4206/D31D4B48498F`](https://github.com/linuxhw/EDID/blob/master/Digital/Samsung/SDC4206/D31D4B48498F). Base EDID + CTA-861 + DisplayID 2.0 with Product Identification (`0x20`), two Type VII timings (`0x22`, 2880x1800), an Adaptive Sync block (`0x2B`, 30-120 Hz and 30-60 Hz descriptors), and a Brightness Luminance Range block (`0x2E`: minimum SDR 0.0005 cd/m², maximum suggested SDR 500 cd/m², maximum boost SDR 1100 cd/m²). The published dump repeats the 384-byte EDID twice; only one complete sequence is stored here. |
| `linuxhw-boe-boe0c67-bb0bd7a62b1e.bin` | BOE `BOE0C67` panel | [`Digital/BOE/BOE0C67/BB0BD7A62B1E`](https://github.com/linuxhw/EDID/blob/master/Digital/BOE/BOE0C67/BB0BD7A62B1E). Base EDID + DisplayID 2.0 extension with a Dynamic Video Timing Range block (`0x25`, 40-60 Hz) and an embedded CTA data block (`0x81`). |
| `linuxhw-rht1234-231597bdcc8a.bin` | `RHT1234` | [`Digital/Others/RHT1234/231597BDCC8A`](https://github.com/linuxhw/EDID/blob/master/Digital/Others/RHT1234/231597BDCC8A). Base EDID + CTA-861 + DisplayID 1.3 Type I detailed timing (3840x2160). |
| `linuxhw-lgd07ab-850201125827.bin` | LG Display `LGD07AB` panel | [`Digital/LG Display/LGD07AB/850201125827`](https://github.com/linuxhw/EDID/blob/master/Digital/LG%20Display/LGD07AB/850201125827). Base EDID + DisplayID 2.0 with Product Identification (`0x20`) and two Type VII detailed timings (`0x22`, 2880x1920). |
| `linuxhw-vsp0ace-bbd85289d441.bin` | `VSP0ACE` | [`Digital/VSP/VSP0ACE/BBD85289D441`](https://github.com/linuxhw/EDID/blob/master/Digital/VSP/VSP0ACE/BBD85289D441). Base EDID + CTA-861 + DisplayID 1.2 with Type I and a VESA DMT timing bitmap (`0x07`, DMT IDs `0x1C`/`0x23`/`0x33`/`0x3A`/`0x45`); VRR 48-165 Hz. |
| `linuxhw-same035-ba65699a0a35.bin` | Samsung `SAME035` | [`Digital/Samsung/SAME035/BA65699A0A35`](https://github.com/linuxhw/EDID/blob/master/Digital/Samsung/SAME035/BA65699A0A35). Base EDID + CTA-861 + DisplayID 2.0 Type X timing block (`0x2A`) with three 240 Hz CVT-RB descriptors; the typed view decodes and expands them. VRR 48-240 Hz. |
| `linuxhw-apple-appae3a-13c3057226b7.bin` | Apple `APPAE3A` | [`Digital/Apple/APPAE3A/13C3057226B7`](https://github.com/linuxhw/EDID/blob/master/Digital/Apple/APPAE3A/13C3057226B7). Base EDID + CTA-861 + a DisplayID 1.2 section that mixes 1.x and 2.0 tags: ContainerID (`0x29`), Display Parameters (`0x01`), vendor-specific `0x7F` (Apple OUI `00-10-FA`, revision `0x81`), Tiled Display Topology (`0x12`), and two `0x7E` vendor blocks (VESA OUI `3A-02-92` and Apple OUI `00-10-FA`). Locks OUI/payload/revision preservation across both vendor tags. |
| `linuxhw-asus-aus25b5-1d0b109a50e2.bin` | ASUS `AUS25B5` | [`Digital/ASUS/AUS25B5/1D0B109A50E2`](https://github.com/linuxhw/EDID/blob/master/Digital/ASUS/AUS25B5/1D0B109A50E2). Base EDID + CTA-861 + DisplayID 1.3 with a Display Interface block (`0x0F`: DisplayPort, four links, version 1.4, 8/10/12 bpc, HDCP 2.0, 0.5% down spread), Color Characteristics (`0x02`), and a Type I detailed timing (`0x03`, 1920x1080). Locks the 1.x `0x0F` Display Interface layout apart from the 2.0 `0x26` Display Interface Features block. |
| `linuxhw-vizio-viz1018-b975628ca28e.bin` | Vizio `VIZ1018` | [`Digital/Vizio/VIZ1018/B975628CA28E`](https://github.com/linuxhw/EDID/blob/master/Digital/Vizio/VIZ1018/B975628CA28E). Base EDID + CTA-861 with a Dolby Vision VSVDB (extended tag `0x01`, OUI `00-D0-46`, version 0) carrying 12-bit primaries, white point, target PQ codes, DM version 2.8, and four trailing vendor bytes. |
| `linuxhw-goldstar-gsm0001-549a07eb853a.bin` | Goldstar `GSM0001` | [`Digital/Goldstar/GSM0001/549A07EB853A`](https://github.com/linuxhw/EDID/blob/master/Digital/Goldstar/GSM0001/549A07EB853A). Base EDID + CTA-861 with a Dolby Vision VSVDB (extended tag `0x01`, OUI `00-D0-46`, version 1, 7-byte vendor payload) using the packed unique-primaries layout, P3-D65 colorimetry, 2160p60, and global dimming. |
| `linuxhw-dell-dela246-4f303139cf4f.bin` | Dell `DELA246` | [`Digital/Dell/DELA246/4F303139CF4F`](https://github.com/linuxhw/EDID/blob/master/Digital/Dell/DELA246/4F303139CF4F). Base EDID + CTA-861 with a Dolby Vision VSVDB (extended tag `0x01`, OUI `00-D0-46`, version 2, 7-byte vendor payload) plus a DisplayID 1.2 extension with one Type I detailed timing (`0x03`). |
| `linuxhw-denon-don0046-3d23e2577321.bin` | Denon `DON0046`, model 70 | [`Digital/DENON/DON0046/3D23E2577321`](https://github.com/linuxhw/EDID/blob/master/Digital/DENON/DON0046/3D23E2577321). Base EDID + CTA-861 with a Dolby Audio Vendor-Specific Audio Data Block (extended tag `0x11`, OUI `00-D0-46`, version 1, all zone flags and Dolby MAT 48 kHz-only set). |
| `linuxhw-hitachi-hec0000-1d0eb12f2abc.bin` | Hitachi `HEC0000` | [`Digital/Hitachi/HEC0000/1D0EB12F2ABC`](https://github.com/linuxhw/EDID/blob/master/Digital/Hitachi/HEC0000/1D0EB12F2ABC). Base EDID + CTA-861 with a Dolby Audio VSADB (`0x11`) and an InfoFrame Data Block (`0x20`: no header, zero VSIFs, one Source Product Description InfoFrame entry). |
| `linuxhw-vizio-viz1044-04b1736297f0.bin` | Vizio `VIZ1044` | [`Digital/Vizio/VIZ1044/04B1736297F0`](https://github.com/linuxhw/EDID/blob/master/Digital/Vizio/VIZ1044/04B1736297F0). Base EDID + CTA-861 with an HDMI Forum Sink Capability Data Block (`0x79`: version 1, 600 MHz, SCDC, ALLM, VRR 40-60 Hz). |
| `linuxhw-philips-phl0000-2e1586318014.bin` | Philips `PHL0000` TV | [`Digital/Philips/PHL0000/2E1586318014`](https://github.com/linuxhw/EDID/blob/master/Digital/Philips/PHL0000/2E1586318014). Base EDID + CTA-861 with a Video Format Preference Data Block (`0x0D`: SVRs VIC 97, 93, 95, 16). |
| `linuxhw-tcl-tcl5655-1723ff2dc6d1.bin` | TCL `TCL5655` TV | [`Digital/TCL/TCL5655/1723FF2DC6D1`](https://github.com/linuxhw/EDID/blob/master/Digital/TCL/TCL5655/1723FF2DC6D1). Base EDID + CTA-861 with an HDMI Audio Data Block (`0x12`: max streams 1, MS NonMixed, two 12-channel LPCM 3D descriptors, 10.2 speaker allocation). |

The linuxhw samples come from the [linuxhw/EDID](https://github.com/linuxhw/EDID)
repository, which publishes decoded EDIDs collected by `hw-probe`. That
repository is licensed CC BY 4.0; the samples are reproduced here with
attribution. EDID payloads are factual device metadata and contain no
user/account identifiers; device serial-number fields may be present.

## Extraction

The linuxhw text dumps are converted back to bytes with the procedure from
that repository's README:

```bash
grep -E '^([a-f0-9]{32}|[a-f0-9 ]{47})$' EDID.txt | tr -d '[:space:]' | xxd -r -p > EDID.bin
```

Some dumps contain the same EDID sequence twice; truncate to the first
`128 * (extension_blocks + 1)` bytes (honouring the HDMI Forum EEODB count when
present) before adding a fixture.

Only add samples with a documented source. Do not synthesise or edit hardware
bytes.