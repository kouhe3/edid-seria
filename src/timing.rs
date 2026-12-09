//! Detailed timing model: the [`DetailedTiming`] type, PC/HDTV preset
//! tables, CVT/CVT-RB/CVT-RB2 timing computation, and DTD field limits.

/// A complete progressive display timing, as held in an EDID DTD or
/// computed by the CVT formulas.
#[derive(Clone, Debug, PartialEq)]
pub struct DetailedTiming {
    /// Horizontal active pixels.
    pub h_active: u32,
    /// Vertical active lines.
    pub v_active: u32,
    /// Horizontal front porch (pixels).
    pub h_front: u32,
    /// Horizontal sync pulse width (pixels).
    pub h_sync: u32,
    /// Horizontal back porch (pixels).
    pub h_back: u32,
    /// Vertical front porch (lines).
    pub v_front: u32,
    /// Vertical sync pulse width (lines).
    pub v_sync: u32,
    /// Vertical back porch (lines).
    pub v_back: u32,
    /// Horizontal border in pixels (DTD byte 15); blanking includes 2× this.
    pub h_border: u32,
    /// Vertical border in lines (DTD byte 16); blanking includes 2× this.
    pub v_border: u32,
    /// Pixel clock in kHz.
    pub pixel_clock_khz: u32,
    /// Horizontal sync polarity (`true` = positive).
    pub h_pol: bool,
    /// Vertical sync polarity (`true` = positive).
    pub v_pol: bool,
    /// Refresh rate in Hz, as computed from clock and totals.
    pub v_rate: f64,
}

impl DetailedTiming {
    /// Horizontal active pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.h_active
    }
    /// Vertical active lines.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.v_active
    }

    /// Human-readable label, e.g. `"1920x1080 @ 60Hz"`.
    #[must_use]
    pub fn label(&self) -> String {
        format!("{}x{} @ {:.0}Hz", self.h_active, self.v_active, self.v_rate)
    }

    /// Look up a standard preset timing by resolution and refresh rate
    /// (within 0.5 Hz); returns `None` when no preset matches.
    #[must_use]
    pub fn compute_blanking(width: u32, height: u32, refresh: f64) -> Option<DetailedTiming> {
        let presets = all_presets();
        presets
            .iter()
            .find(|p| {
                p.h_active == width && p.v_active == height && (p.v_rate - refresh).abs() < 0.5
            })
            .cloned()
    }

    /// Look up a standard HDTV/CEA timing without considering PC presets.
    #[must_use]
    pub fn compute_hdtv_blanking(width: u32, height: u32, refresh: f64) -> Option<DetailedTiming> {
        hdtv_presets().into_iter().find(|preset| {
            preset.h_active == width
                && preset.v_active == height
                && (preset.v_rate - refresh).abs() < 0.5
        })
    }

    /// Total horizontal pixels (active + blanking + 2×border).
    #[must_use]
    pub fn h_total(&self) -> u32 {
        self.h_active
            .saturating_add(self.h_front)
            .saturating_add(self.h_sync)
            .saturating_add(self.h_back)
            .saturating_add(self.h_border.saturating_mul(2))
    }

    /// Total vertical lines (active + blanking + 2×border).
    #[must_use]
    pub fn v_total(&self) -> u32 {
        self.v_active
            .saturating_add(self.v_front)
            .saturating_add(self.v_sync)
            .saturating_add(self.v_back)
            .saturating_add(self.v_border.saturating_mul(2))
    }
    /// Format this timing as an X11 / xrandr Modeline string.
    ///
    /// If `name` is `None`, a default label like `"1920x1080_60.00"` is generated.
    #[must_use]
    pub fn to_modeline(&self, name: Option<&str>) -> String {
        let label = name
            .map(|s| s.to_owned())
            .unwrap_or_else(|| format!("{}x{}_{:.2}", self.h_active, self.v_active, self.v_rate));
        let dot_clock = self.pixel_clock_khz as f64 / 1000.0;
        let dot_clock_str = if self.pixel_clock_khz.is_multiple_of(10) {
            format!("{dot_clock:.2}")
        } else {
            format!("{dot_clock:.3}")
        };
        let h_sync_start = self.h_active.saturating_add(self.h_front);
        let h_sync_end = h_sync_start.saturating_add(self.h_sync);
        let h_total = self.h_total();
        let v_sync_start = self.v_active.saturating_add(self.v_front);
        let v_sync_end = v_sync_start.saturating_add(self.v_sync);
        let v_total = self.v_total();
        let h_pol_str = if self.h_pol { "+hsync" } else { "-hsync" };
        let v_pol_str = if self.v_pol { "+vsync" } else { "-vsync" };

        format!(
            "Modeline \"{label}\" {dot_clock_str} {} {h_sync_start} {h_sync_end} {h_total} {} {v_sync_start} {v_sync_end} {v_total} {h_pol_str} {v_pol_str}",
            self.h_active, self.v_active
        )
    }

    /// Convert this detailed timing into a DisplayID detailed timing entry.
    ///
    /// Total blanking is computed as front porch + sync width + back porch
    /// plus any border, and the sync polarity flags and preferred indicator
    /// are mapped directly.
    #[must_use]
    pub fn to_display_id(&self, preferred: bool) -> crate::extensions::DisplayIdDetailedTiming {
        crate::extensions::DisplayIdDetailedTiming {
            pixel_clock_khz: self.pixel_clock_khz,
            h_active: self.h_active,
            h_blank: self
                .h_front
                .saturating_add(self.h_sync)
                .saturating_add(self.h_back)
                .saturating_add(self.h_border.saturating_mul(2)),
            h_sync_offset: self.h_front,
            h_sync_width: self.h_sync,
            v_active: self.v_active,
            v_blank: self
                .v_front
                .saturating_add(self.v_sync)
                .saturating_add(self.v_back)
                .saturating_add(self.v_border.saturating_mul(2)),
            v_sync_offset: self.v_front,
            v_sync_width: self.v_sync,
            h_sync_positive: self.h_pol,
            v_sync_positive: self.v_pol,
            aspect_ratio: crate::extensions::DisplayIdAspectRatio::Calculated,
            interlaced: false,
            stereo_3d: crate::extensions::DisplayIdStereo3d::Mono,
            preferred,
            ycbcr420: false,
        }
    }

    /// Parse an X11 / xrandr Modeline string into a DetailedTiming.
    pub fn from_modeline(s: &str) -> Result<Self, crate::error::ModelineError> {
        use crate::error::ModelineError;

        let tokens: Vec<&str> = s.split_whitespace().collect();
        if tokens.is_empty() {
            return Err(ModelineError::InsufficientTokens);
        }

        let mut idx = 0;
        if tokens[idx].eq_ignore_ascii_case("modeline") {
            idx += 1;
        }
        if idx >= tokens.len() {
            return Err(ModelineError::InsufficientTokens);
        }

        // Skip mode name (may be quoted with spaces, quoted without spaces, or unquoted text)
        if tokens[idx].starts_with('"') {
            while idx < tokens.len() {
                let token = tokens[idx];
                idx += 1;
                if (token.len() > 1 && token.ends_with('"')) || (token == "\"" && idx > 1) {
                    break;
                }
            }
        } else if tokens[idx].parse::<f64>().is_err() {
            idx += 1;
        }

        if tokens.len() - idx < 9 {
            return Err(ModelineError::InsufficientTokens);
        }

        let parse_f64 = |token: &str| -> Result<f64, ModelineError> {
            token
                .parse::<f64>()
                .map_err(|_| ModelineError::InvalidNumber {
                    token: token.to_owned(),
                })
        };
        let parse_u32 = |token: &str| -> Result<u32, ModelineError> {
            token
                .parse::<u32>()
                .map_err(|_| ModelineError::InvalidNumber {
                    token: token.to_owned(),
                })
        };

        let dot_clock_mhz = parse_f64(tokens[idx])?;
        if dot_clock_mhz <= 0.0 {
            return Err(ModelineError::InvalidPixelClock);
        }
        let h_active = parse_u32(tokens[idx + 1])?;
        let h_sync_start = parse_u32(tokens[idx + 2])?;
        let h_sync_end = parse_u32(tokens[idx + 3])?;
        let h_total = parse_u32(tokens[idx + 4])?;
        let v_active = parse_u32(tokens[idx + 5])?;
        let v_sync_start = parse_u32(tokens[idx + 6])?;
        let v_sync_end = parse_u32(tokens[idx + 7])?;
        let v_total = parse_u32(tokens[idx + 8])?;

        if h_active == 0 || v_active == 0 {
            return Err(ModelineError::InvalidGeometry(
                "active area must be non-zero",
            ));
        }
        if h_sync_start < h_active {
            return Err(ModelineError::InvalidGeometry("hsync start < hactive"));
        }
        if h_sync_end < h_sync_start {
            return Err(ModelineError::InvalidGeometry("hsync end < hsync start"));
        }
        if h_total < h_sync_end {
            return Err(ModelineError::InvalidGeometry("htotal < hsync end"));
        }
        if v_sync_start < v_active {
            return Err(ModelineError::InvalidGeometry("vsync start < vactive"));
        }
        if v_sync_end < v_sync_start {
            return Err(ModelineError::InvalidGeometry("vsync end < vsync start"));
        }
        if v_total < v_sync_end {
            return Err(ModelineError::InvalidGeometry("vtotal < vsync end"));
        }
        if h_total == 0 || v_total == 0 {
            return Err(ModelineError::InvalidGeometry(
                "total area must be non-zero",
            ));
        }
        let pixel_clock_khz = (dot_clock_mhz * 1000.0).round() as u32;
        let h_front = h_sync_start - h_active;
        let h_sync = h_sync_end - h_sync_start;
        let h_back = h_total - h_sync_end;
        let v_front = v_sync_start - v_active;
        let v_sync = v_sync_end - v_sync_start;
        let v_back = v_total - v_sync_end;

        let mut h_pol = false;
        let mut v_pol = false;
        for &flag in &tokens[idx + 9..] {
            if flag.eq_ignore_ascii_case("+hsync") {
                h_pol = true;
            } else if flag.eq_ignore_ascii_case("-hsync") {
                h_pol = false;
            } else if flag.eq_ignore_ascii_case("+vsync") {
                v_pol = true;
            } else if flag.eq_ignore_ascii_case("-vsync") {
                v_pol = false;
            }
        }

        let v_rate = (pixel_clock_khz as f64 * 1000.0) / (h_total as f64 * v_total as f64);

        Ok(DetailedTiming {
            h_active,
            v_active,
            h_front,
            h_sync,
            h_back,
            v_front,
            v_sync,
            v_back,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz,
            h_pol,
            v_pol,
            v_rate,
        })
    }
}

/// EDID DTD field limits (E-EDID 1.4 §3.10.2).
///
/// Unlike [`dtd_fits`], this function reports the first invalid field and uses
/// checked arithmetic for blanking totals. Pixel clocks below 10 MHz are
/// rejected because the EDID reader treats them as invalid timing data.
pub fn validate_dtd(t: &DetailedTiming) -> Result<(), crate::error::DtdError> {
    use crate::error::{DtdError, DtdField};

    fn limit(field: DtdField, value: u32, max: u32) -> Result<(), DtdError> {
        if value > max {
            Err(DtdError::FieldOutOfRange { field, value, max })
        } else {
            Ok(())
        }
    }

    fn positive(field: DtdField, value: u32, max: u32) -> Result<(), DtdError> {
        if value == 0 {
            Err(DtdError::InvalidField { field, value })
        } else {
            limit(field, value, max)
        }
    }

    positive(DtdField::HorizontalActive, t.h_active, 4095)?;
    positive(DtdField::VerticalActive, t.v_active, 4095)?;
    limit(DtdField::HorizontalFrontPorch, t.h_front, 1023)?;
    limit(DtdField::HorizontalSync, t.h_sync, 1023)?;
    limit(DtdField::VerticalFrontPorch, t.v_front, 63)?;
    limit(DtdField::VerticalSync, t.v_sync, 63)?;
    limit(DtdField::HorizontalBorder, t.h_border, 255)?;
    limit(DtdField::VerticalBorder, t.v_border, 255)?;
    if t.pixel_clock_khz < 10_000 {
        return Err(DtdError::InvalidField {
            field: DtdField::PixelClockKHz,
            value: t.pixel_clock_khz,
        });
    }
    limit(DtdField::PixelClockKHz, t.pixel_clock_khz, 655_350)?;

    let h_blank = t
        .h_front
        .checked_add(t.h_sync)
        .and_then(|value| value.checked_add(t.h_back))
        .and_then(|value| {
            t.h_border
                .checked_mul(2)
                .and_then(|border| value.checked_add(border))
        })
        .ok_or(DtdError::ArithmeticOverflow)?;
    limit(DtdField::HorizontalBlanking, h_blank, 4095)?;

    let v_blank = t
        .v_front
        .checked_add(t.v_sync)
        .and_then(|value| value.checked_add(t.v_back))
        .and_then(|value| {
            t.v_border
                .checked_mul(2)
                .and_then(|border| value.checked_add(border))
        })
        .ok_or(DtdError::ArithmeticOverflow)?;
    limit(DtdField::VerticalBlanking, v_blank, 4095)?;
    Ok(())
}

/// Determine whether a timing fits all EDID DTD fields.
#[must_use]
pub fn dtd_fits(t: &DetailedTiming) -> bool {
    validate_dtd(t).is_ok()
}
fn pc_presets() -> Vec<DetailedTiming> {
    vec![
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 88,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 148500,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 528,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 148500,
            h_pol: true,
            v_pol: true,
            v_rate: 50.0,
        },
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 638,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 148500,
            h_pol: true,
            v_pol: true,
            v_rate: 48.0,
        },
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 88,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 74250,
            h_pol: true,
            v_pol: true,
            v_rate: 30.0,
        },
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 528,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 74250,
            h_pol: true,
            v_pol: true,
            v_rate: 25.0,
        },
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 638,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 74250,
            h_pol: true,
            v_pol: true,
            v_rate: 24.0,
        },
        DetailedTiming {
            h_active: 1600,
            v_active: 900,
            h_front: 24,
            h_sync: 80,
            h_back: 96,
            v_front: 1,
            v_sync: 3,
            v_back: 96,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 108000,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 1366,
            v_active: 768,
            h_front: 70,
            h_sync: 143,
            h_back: 213,
            v_front: 3,
            v_sync: 3,
            v_back: 24,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 85500,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 1360,
            v_active: 768,
            h_front: 64,
            h_sync: 112,
            h_back: 256,
            v_front: 3,
            v_sync: 6,
            v_back: 18,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 85500,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 1280,
            v_active: 720,
            h_front: 110,
            h_sync: 40,
            h_back: 220,
            v_front: 5,
            v_sync: 5,
            v_back: 20,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 74250,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 1280,
            v_active: 720,
            h_front: 440,
            h_sync: 40,
            h_back: 220,
            v_front: 5,
            v_sync: 5,
            v_back: 20,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 74250,
            h_pol: true,
            v_pol: true,
            v_rate: 50.0,
        },
        DetailedTiming {
            h_active: 1600,
            v_active: 1200,
            h_front: 64,
            h_sync: 192,
            h_back: 304,
            v_front: 1,
            v_sync: 3,
            v_back: 46,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 162000,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 1280,
            v_active: 1024,
            h_front: 48,
            h_sync: 112,
            h_back: 248,
            v_front: 1,
            v_sync: 3,
            v_back: 38,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 108000,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 1280,
            v_active: 1024,
            h_front: 16,
            h_sync: 144,
            h_back: 248,
            v_front: 1,
            v_sync: 3,
            v_back: 38,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 135000,
            h_pol: true,
            v_pol: true,
            v_rate: 75.0,
        },
        DetailedTiming {
            h_active: 1024,
            v_active: 768,
            h_front: 24,
            h_sync: 136,
            h_back: 160,
            v_front: 3,
            v_sync: 6,
            v_back: 29,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 65000,
            h_pol: false,
            v_pol: false,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 1024,
            v_active: 768,
            h_front: 16,
            h_sync: 96,
            h_back: 176,
            v_front: 1,
            v_sync: 3,
            v_back: 28,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 78750,
            h_pol: true,
            v_pol: true,
            v_rate: 75.0,
        },
        DetailedTiming {
            h_active: 800,
            v_active: 600,
            h_front: 40,
            h_sync: 128,
            h_back: 88,
            v_front: 1,
            v_sync: 4,
            v_back: 23,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 40000,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 800,
            v_active: 600,
            h_front: 16,
            h_sync: 80,
            h_back: 160,
            v_front: 1,
            v_sync: 3,
            v_back: 21,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 49500,
            h_pol: true,
            v_pol: true,
            v_rate: 75.0,
        },
        DetailedTiming {
            h_active: 640,
            v_active: 480,
            h_front: 16,
            h_sync: 96,
            h_back: 48,
            v_front: 10,
            v_sync: 2,
            v_back: 33,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 25175,
            h_pol: false,
            v_pol: false,
            v_rate: 60.0,
        },
    ]
}

/// HDTV preset timings ported from CRU DetailedResolutionClass::AutomaticHDTV[]
/// (subset — 1080p to 4K common rates only; full table in C++ source)
fn hdtv_presets() -> Vec<DetailedTiming> {
    vec![
        // 3840x2160 (120/100 Hz need >655.35 MHz pixel clock — not representable in a DTD)
        DetailedTiming {
            h_active: 3840,
            v_active: 2160,
            h_front: 176,
            h_sync: 88,
            h_back: 296,
            v_front: 8,
            v_sync: 10,
            v_back: 72,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 594000,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 3840,
            v_active: 2160,
            h_front: 176,
            h_sync: 88,
            h_back: 296,
            v_front: 8,
            v_sync: 10,
            v_back: 72,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 297000,
            h_pol: true,
            v_pol: true,
            v_rate: 30.0,
        },
        // 1920x1080
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 88,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 297000,
            h_pol: true,
            v_pol: true,
            v_rate: 120.0,
        },
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 528,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 297000,
            h_pol: true,
            v_pol: true,
            v_rate: 100.0,
        },
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 88,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 148500,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 528,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 148500,
            h_pol: true,
            v_pol: true,
            v_rate: 50.0,
        },
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 638,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 148500,
            h_pol: true,
            v_pol: true,
            v_rate: 48.0,
        },
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 88,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 74250,
            h_pol: true,
            v_pol: true,
            v_rate: 30.0,
        },
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 528,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 74250,
            h_pol: true,
            v_pol: true,
            v_rate: 25.0,
        },
        DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 638,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 74250,
            h_pol: true,
            v_pol: true,
            v_rate: 24.0,
        },
        // 1280x720
        DetailedTiming {
            h_active: 1280,
            v_active: 720,
            h_front: 110,
            h_sync: 40,
            h_back: 220,
            v_front: 5,
            v_sync: 5,
            v_back: 20,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 148500,
            h_pol: true,
            v_pol: true,
            v_rate: 120.0,
        },
        DetailedTiming {
            h_active: 1280,
            v_active: 720,
            h_front: 440,
            h_sync: 40,
            h_back: 220,
            v_front: 5,
            v_sync: 5,
            v_back: 20,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 148500,
            h_pol: true,
            v_pol: true,
            v_rate: 100.0,
        },
        DetailedTiming {
            h_active: 720,
            v_active: 480,
            h_front: 16,
            h_sync: 62,
            h_back: 60,
            v_front: 9,
            v_sync: 6,
            v_back: 30,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 27000,
            h_pol: false,
            v_pol: false,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 720,
            v_active: 576,
            h_front: 12,
            h_sync: 64,
            h_back: 68,
            v_front: 5,
            v_sync: 5,
            v_back: 39,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 27000,
            h_pol: false,
            v_pol: false,
            v_rate: 50.0,
        },
    ]
}

fn common_wide_presets() -> Vec<DetailedTiming> {
    vec![
        DetailedTiming {
            h_active: 1280,
            v_active: 800,
            h_front: 48,
            h_sync: 32,
            h_back: 80,
            v_front: 3,
            v_sync: 6,
            v_back: 22,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 71800,
            h_pol: true,
            v_pol: false,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 1920,
            v_active: 1200,
            h_front: 48,
            h_sync: 32,
            h_back: 80,
            v_front: 3,
            v_sync: 6,
            v_back: 26,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 154130,
            h_pol: true,
            v_pol: false,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 2560,
            v_active: 1440,
            h_front: 48,
            h_sync: 32,
            h_back: 80,
            v_front: 3,
            v_sync: 5,
            v_back: 33,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 241700,
            h_pol: true,
            v_pol: false,
            v_rate: 60.0,
        },
        DetailedTiming {
            h_active: 3440,
            v_active: 1440,
            h_front: 48,
            h_sync: 32,
            h_back: 80,
            v_front: 3,
            v_sync: 5,
            v_back: 33,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 319900,
            h_pol: true,
            v_pol: false,
            v_rate: 60.0,
        },
    ]
}

/// All PC and HDTV preset timings, built once and returned as a static slice.
#[must_use]
pub fn all_presets() -> &'static [DetailedTiming] {
    use std::sync::LazyLock;
    static PRESETS: LazyLock<Vec<DetailedTiming>> = LazyLock::new(|| {
        let mut v = pc_presets();
        v.extend(common_wide_presets());
        v.extend(hdtv_presets());
        v
    });
    &PRESETS
}

// ---------------------------------------------------------------------------
// CVT / CVT-RB / CVT-RB2 timing computation
// Ported from cvt12.c: Coordinated Video Timings v1.1 and v1.2
// Reference: https://github.com/kevinlekiller/cvt_modeline_calculator_12
// ---------------------------------------------------------------------------

/// CVT 1.1 constants
const CLOCK_STEP_V1: f64 = 0.250;
const CELL_GRAN_V1: f64 = 8.0;
const MIN_V_BPORCH_V1: f64 = 7.0;
const MIN_V_PORCH: f64 = 3.0;
const H_SYNC_PER: f64 = 8.0;
const M: f64 = 600.0;
const C: f64 = 40.0;
const K: f64 = 128.0;
const J: f64 = 20.0;
const MIN_VSYNC_BP: f64 = 550.0; // µs

// CVT 1.1 Reduced Blanking
const RB_MIN_V_BPORCH: f64 = 7.0;
const RB_MIN_V_BLANK: f64 = 460.0; // µs
const RB_H_SYNC: u32 = 32;
const RB_V1_H_BLANK: f64 = 160.0;
const RB_V1_V_FPORCH: f64 = 3.0;

// CVT 1.2 (RB2) overrides
const CLOCK_STEP_V2: f64 = 0.001;
const CELL_GRAN_V2: f64 = 1.0;
const MIN_V_BPORCH_V2: f64 = 6.0;
const RB_V2_V_FPORCH: f64 = 1.0;
const RB_V2_H_BLANK: f64 = 80.0;
const RB_V2_V_SYNC: f64 = 8.0;

// CVT 1.2 reduced blanking v3 (RB3) defaults
const RB_V3_H_BLANK: u16 = 80;
const RB_V3_MIN_V_BLANK_US: u16 = 460;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
/// Which CVT variant to use for timing computation.
pub enum TimingFormula {
    /// Do not compute: used to mark timings entered by hand.
    Manual,
    /// CVT 1.1 with normal blanking.
    CVT,
    /// CVT 1.1 with reduced blanking.
    CVTRB,
    /// CVT 1.2 with reduced blanking v2 (recommended for PC monitors).
    CVTRB2,
    /// CVT 1.2 with reduced blanking v3 (DisplayID Type X, formula 3).
    CVTRB3,
}

/// Optional parameters for CVT-RB3 timing computation.
///
/// The defaults reproduce the base RB3 mode: 80-pixel horizontal blanking,
/// a 460 µs minimum vertical blanking time, and a centred vertical sync.
/// Values outside the per-field ranges are clamped the same way as
/// `edid-decode`'s CVT calculator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CvtRb3Options {
    /// Horizontal blanking in pixels; rounded down to a multiple of 8 and
    /// clamped to 80..=200.
    pub h_blank: u16,
    /// Minimum vertical blanking time in microseconds; clamped to 300..=440
    /// or 460..=920.
    pub min_v_blank_us: u16,
    /// Place the vertical sync pulse as early as possible.
    pub early_vsync: bool,
}

impl Default for CvtRb3Options {
    fn default() -> Self {
        Self {
            h_blank: RB_V3_H_BLANK,
            min_v_blank_us: RB_V3_MIN_V_BLANK_US,
            early_vsync: false,
        }
    }
}

impl CvtRb3Options {
    /// Apply the CVT-RB3 clamp rules.
    fn normalized(self) -> Self {
        let h_blank = (self.h_blank & !0x7).clamp(80, 200);
        let min_v_blank_us = if self.min_v_blank_us < 300 {
            300
        } else if self.min_v_blank_us > 440 && self.min_v_blank_us < 460 {
            460
        } else if self.min_v_blank_us > 920 {
            920
        } else {
            self.min_v_blank_us
        };
        Self {
            h_blank,
            min_v_blank_us,
            early_vsync: self.early_vsync,
        }
    }
}

/// Compute timing via the CVT formula.
///
/// Returns `None` if the requested parameters are out of range
/// (`freq` must be in (0, 1000] Hz, or the formula degenerates).
/// [`TimingFormula::CVTRB3`] uses [`CvtRb3Options::default`]; use
/// [`compute_cvt_rb3`] to supply custom RB3 parameters.
#[must_use]
pub fn compute_cvt(
    h_pixels: u32,
    v_lines: u32,
    freq: f64,
    formula: TimingFormula,
) -> Option<DetailedTiming> {
    compute_cvt_impl(h_pixels, v_lines, freq, formula, None, 1.0)
}

/// Compute a CVT-RB3 timing with explicit blanking options.
///
/// Returns `None` under the same conditions as [`compute_cvt`].
#[must_use]
pub fn compute_cvt_rb3(
    h_pixels: u32,
    v_lines: u32,
    freq: f64,
    options: CvtRb3Options,
) -> Option<DetailedTiming> {
    compute_cvt_impl(
        h_pixels,
        v_lines,
        freq,
        TimingFormula::CVTRB3,
        Some(options),
        1.0,
    )
}

/// Compute a reduced-blanking timing with an alternate refresh multiplier.
///
/// Used by DisplayID Type X CVT-RB2 descriptors whose `VR_HB` bit selects the
/// 1000/1001 video refresh variant.
pub(crate) fn compute_cvt_scaled(
    h_pixels: u32,
    v_lines: u32,
    freq: f64,
    formula: TimingFormula,
    refresh_multiplier: f64,
) -> Option<DetailedTiming> {
    compute_cvt_impl(h_pixels, v_lines, freq, formula, None, refresh_multiplier)
}

fn compute_cvt_impl(
    h_pixels: u32,
    v_lines: u32,
    freq: f64,
    formula: TimingFormula,
    rb3_options: Option<CvtRb3Options>,
    refresh_multiplier: f64,
) -> Option<DetailedTiming> {
    if h_pixels == 0
        || v_lines == 0
        || !freq.is_finite()
        || freq <= 0.0
        || freq > 1000.0
        || !refresh_multiplier.is_finite()
        || refresh_multiplier <= 0.0
    {
        return None;
    }
    let reduced = match formula {
        TimingFormula::Manual => return None,
        TimingFormula::CVT => 0,
        TimingFormula::CVTRB => 1,
        TimingFormula::CVTRB2 => 2,
        TimingFormula::CVTRB3 => 3,
    };
    let rb3 = if reduced == 3 {
        Some(rb3_options.unwrap_or_default().normalized())
    } else {
        None
    };
    let cell_gran = if reduced == 2 {
        CELL_GRAN_V2
    } else {
        CELL_GRAN_V1
    };
    let clock_step = if reduced >= 2 {
        CLOCK_STEP_V2
    } else {
        CLOCK_STEP_V1
    };

    let h_pixels_rnd = (h_pixels as f64 / cell_gran).floor() * cell_gran;

    // Determine aspect ratio → vsync lines (per CVT table); RB2/RB3 fix it at 8.
    let v_sync = if reduced >= 2 {
        RB_V2_V_SYNC
    } else {
        vsync_lines(h_pixels_rnd as u32, v_lines, cell_gran)
    };
    let v_lines_rnd = v_lines as f64;
    let total_active_pixels = h_pixels_rnd;

    let (h_blank, v_front, v_back, act_pixel_freq, h_sync) = if reduced == 0 {
        // --- normal blanking (CVT 1.1) ---
        let h_period_est =
            ((1.0 / freq) - MIN_VSYNC_BP / 1_000_000.0) / (v_lines_rnd + MIN_V_PORCH) * 1_000_000.0;
        let mut v_sync_bp = (MIN_VSYNC_BP / h_period_est).floor() + 1.0;
        if v_sync_bp < v_sync + MIN_V_BPORCH_V1 {
            v_sync_bp = v_sync + MIN_V_BPORCH_V1;
        }
        let v_front = MIN_V_PORCH;
        let v_back = v_sync_bp - v_sync;
        let c_prime = ((C - J) * K / 256.0) + J;
        let m_prime = M * K / 256.0;
        let ideal_duty = c_prime - m_prime * h_period_est / 1000.0;
        let cur_duty = if ideal_duty < 20.0 { 20.0 } else { ideal_duty };
        let h_blank = (total_active_pixels * cur_duty / (100.0 - cur_duty) / (2.0 * cell_gran))
            .floor()
            * (2.0 * cell_gran);
        let total_pixels = total_active_pixels + h_blank;

        let mut act_pixel_freq = total_pixels / h_period_est;
        act_pixel_freq = clock_step * (act_pixel_freq / clock_step).floor();
        let h_sync = (H_SYNC_PER / 100.0 * total_pixels / cell_gran).floor() * cell_gran;

        (h_blank, v_front, v_back, act_pixel_freq, h_sync)
    } else {
        // --- reduced blanking (CVT-RB / RB2 / RB3) ---
        let h_blank = match reduced {
            1 => RB_V1_H_BLANK,
            2 => RB_V2_H_BLANK,
            3 => rb3.map_or(f64::from(RB_V3_H_BLANK), |options| {
                f64::from(options.h_blank)
            }),
            _ => unreachable!(),
        };
        let rb_min_v_blank =
            rb3.map_or(RB_MIN_V_BLANK, |options| f64::from(options.min_v_blank_us));
        let rb_v_fporch = if reduced >= 2 {
            RB_V2_V_FPORCH
        } else {
            RB_V1_V_FPORCH
        };
        let rb_min_v_bporch = if reduced >= 2 {
            MIN_V_BPORCH_V2
        } else {
            RB_MIN_V_BPORCH
        };
        let h_period_est = (1_000_000.0 / freq - rb_min_v_blank) / v_lines_rnd;
        if h_period_est <= 0.0 {
            return None;
        }
        let vbi_lines = (rb_min_v_blank / h_period_est).floor() + 1.0;
        let rb_min_vbi = rb_v_fporch + v_sync + rb_min_v_bporch;
        let v_blank = if vbi_lines < rb_min_vbi {
            rb_min_vbi
        } else {
            vbi_lines
        };
        let mut rb_v_bporch = rb_min_v_bporch;
        if reduced == 3 && rb3.is_some_and(|options| options.early_vsync) {
            rb_v_bporch = (vbi_lines / 2.0).floor();
            if v_blank - rb_v_bporch - v_sync < rb_v_fporch {
                rb_v_bporch = v_blank - v_sync - rb_v_fporch;
            }
        }
        let v_sync_bp = if reduced == 1 {
            v_blank - rb_v_fporch
        } else {
            v_sync + rb_v_bporch
        };
        let v_back = v_sync_bp - v_sync;
        let v_front = v_blank - v_back - v_sync;
        let total_v_lines = v_blank + v_lines_rnd;
        let total_pixels = total_active_pixels + h_blank;
        let mut act_pixel_freq =
            freq * total_v_lines * total_pixels * refresh_multiplier / 1_000_000.0;
        act_pixel_freq = if reduced == 3 {
            clock_step * (act_pixel_freq / clock_step).ceil()
        } else {
            clock_step * (act_pixel_freq / clock_step).floor()
        };

        (h_blank, v_front, v_back, act_pixel_freq, RB_H_SYNC as f64)
    };

    // RB2/RB3 use an 8-pixel front porch; CVT and RB1 split blanking evenly.
    let h_front = if reduced >= 2 {
        8.0
    } else {
        h_blank / 2.0 - h_sync
    };
    let h_back = h_blank - h_front - h_sync;

    // Polarity: CVT = -H/+V, reduced blanking = +H/-V
    let h_pol = reduced != 0;
    let v_pol = reduced == 0;

    Some(DetailedTiming {
        h_active: h_pixels_rnd as u32,
        v_active: v_lines,
        h_front: h_front as u32,
        h_sync: h_sync as u32,
        h_back: h_back as u32,
        v_front: v_front as u32,
        v_sync: v_sync as u32,
        v_back: v_back as u32,
        h_border: 0,
        v_border: 0,
        pixel_clock_khz: (act_pixel_freq * 1000.0).round() as u32,
        h_pol,
        v_pol,
        v_rate: freq * refresh_multiplier,
    })
}

/// Determine VSync width based on aspect ratio (CVT 1.1 table)
fn vsync_lines(h_px: u32, v_lines: u32, cell_gran: f64) -> f64 {
    let v = v_lines as f64;
    let ratios: [(f64, f64); 5] = [
        (4.0 / 3.0, 4.0),
        (16.0 / 9.0, 5.0),
        (16.0 / 10.0, 6.0),
        (5.0 / 4.0, 7.0),
        (15.0 / 9.0, 7.0),
    ];
    for &(ratio, vsync) in &ratios {
        let expected = cell_gran * (v * ratio / cell_gran).floor();
        if (h_px as f64 - expected).abs() < 0.5 {
            return vsync;
        }
    }
    10.0 // unknown aspect ratio → default
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pc_presets_are_valid() {
        for p in pc_presets() {
            assert!(p.h_active > 0);
            assert!(p.v_active > 0);
            assert!(p.v_rate > 0.0);
        }
    }

    #[test]
    fn hdtv_presets_are_valid() {
        for p in hdtv_presets() {
            assert!(p.h_active > 0);
            assert!(p.v_active > 0);
            assert!(p.v_rate > 0.0);
        }
    }

    /// Every preset's pixel clock must actually produce its labeled refresh rate,
    /// and must be representable in an EDID DTD (12-bit active, <= 655.35 MHz).
    #[test]
    fn preset_clocks_match_rates() {
        for p in all_presets() {
            let h_total = p.h_active + p.h_front + p.h_sync + p.h_back;
            let v_total = p.v_active + p.v_front + p.v_sync + p.v_back;
            let actual = p.pixel_clock_khz as f64 * 1000.0 / (h_total as f64 * v_total as f64);
            assert!(
                (actual - p.v_rate).abs() < 0.5,
                "{}x{}@{}: clock gives {:.2} Hz",
                p.h_active,
                p.v_active,
                p.v_rate,
                actual
            );
            assert!(p.h_active <= 4095 && p.v_active <= 4095);
            assert!(p.pixel_clock_khz <= 655_350);
        }
    }

    #[test]
    fn cvt_1080p60_normal() {
        let t = compute_cvt(1920, 1080, 60.0, TimingFormula::CVT).unwrap();
        assert_eq!(t.h_active, 1920);
        assert_eq!(t.v_active, 1080);
        assert!(!t.h_pol); // CVT = negative hsync
        assert!(t.v_pol); // CVT = positive vsync
        assert!(t.h_sync > 0);
        assert!(t.h_front > 0);
        assert!(t.h_back > 0);
        assert!(t.v_sync > 0);
        assert!(t.v_front > 0);
        assert!(t.v_back > 0);
        let h_total = t.h_active + t.h_front + t.h_sync + t.h_back;

        let v_total = t.v_active + t.v_front + t.v_sync + t.v_back;
        assert!(h_total > t.h_active);
        assert!(v_total > t.v_active);
        assert!((t.v_rate - 60.0).abs() < 0.5);
    }
    #[test]
    fn common_wide_and_high_resolution_presets_are_available() {
        for &(width, height, refresh) in &[
            (1280, 800, 60.0),
            (1920, 1200, 60.0),
            (2560, 1440, 60.0),
            (3440, 1440, 60.0),
        ] {
            assert!(
                DetailedTiming::compute_blanking(width, height, refresh).is_some(),
                "missing preset {width}x{height}@{refresh}"
            );
        }
    }

    #[test]
    fn cvt_1080p60_rb() {
        let t = compute_cvt(1920, 1080, 60.0, TimingFormula::CVTRB).unwrap();
        assert_eq!(t.h_active, 1920);
        assert_eq!(t.v_active, 1080);
        assert!(t.h_pol); // RB = positive hsync
        assert!(!t.v_pol); // RB = negative vsync
        assert_eq!(t.h_sync, 32); // RB always 32
    }

    #[test]
    fn cvt_2560x1440_144_rb2() {
        let t = compute_cvt(2560, 1440, 144.0, TimingFormula::CVTRB2).unwrap();
        assert_eq!(t.h_active, 2560);
        assert_eq!(t.v_active, 1440);
        assert_eq!(t.h_sync, 32); // RB2 sync = 32
        assert!(t.h_pol);
        assert!(!t.v_pol);
        assert!((t.v_rate - 144.0).abs() < 1.0);
    }

    #[test]
    fn cvt_3840x2160_240_rb3_defaults() {
        let t = compute_cvt(3840, 2160, 240.0, TimingFormula::CVTRB3).unwrap();
        assert_eq!((t.h_front, t.h_sync, t.h_back), (8, 32, 40));
        assert_eq!((t.v_front, t.v_sync, t.v_back), (255, 8, 6));
        assert_eq!(t.pixel_clock_khz, 2_285_204);
        assert!(t.h_pol);
        assert!(!t.v_pol);
        assert_eq!(
            compute_cvt_rb3(3840, 2160, 240.0, CvtRb3Options::default()),
            Some(t)
        );
    }

    #[test]
    fn cvt_rb3_early_vsync_and_blanking_options() {
        let early = compute_cvt_rb3(
            1920,
            1080,
            240.0,
            CvtRb3Options {
                early_vsync: true,
                ..CvtRb3Options::default()
            },
        )
        .unwrap();
        assert_eq!((early.v_front, early.v_sync, early.v_back), (60, 8, 67));
        assert_eq!(early.pixel_clock_khz, 583_200);

        let wide_blank = compute_cvt_rb3(
            3840,
            2160,
            240.0,
            CvtRb3Options {
                h_blank: 144,
                min_v_blank_us: 440,
                early_vsync: true,
            },
        )
        .unwrap();
        assert_eq!(
            (wide_blank.h_front, wide_blank.h_sync, wide_blank.h_back),
            (8, 32, 104)
        );
        assert_eq!(
            (wide_blank.v_front, wide_blank.v_sync, wide_blank.v_back),
            (120, 8, 128)
        );
        assert_eq!(wide_blank.pixel_clock_khz, 2_310_083);

        let extra_blank = compute_cvt_rb3(
            3840,
            2160,
            240.0,
            CvtRb3Options {
                min_v_blank_us: 320,
                ..CvtRb3Options::default()
            },
        )
        .unwrap();
        assert_eq!(
            (extra_blank.v_front, extra_blank.v_sync, extra_blank.v_back),
            (166, 8, 6)
        );
        assert_eq!(extra_blank.pixel_clock_khz, 2_201_472);
    }

    #[test]
    fn cvt_rb3_clamps_options() {
        let clamped = compute_cvt_rb3(
            3840,
            2160,
            240.0,
            CvtRb3Options {
                h_blank: 0,
                min_v_blank_us: 1000,
                early_vsync: false,
            },
        )
        .unwrap();
        let explicit = compute_cvt_rb3(
            3840,
            2160,
            240.0,
            CvtRb3Options {
                h_blank: 80,
                min_v_blank_us: 920,
                early_vsync: false,
            },
        )
        .unwrap();
        assert_eq!(clamped, explicit);

        let rounded = compute_cvt_rb3(
            1920,
            1080,
            240.0,
            CvtRb3Options {
                h_blank: 91,
                ..CvtRb3Options::default()
            },
        )
        .unwrap();
        assert_eq!(rounded.h_total() - rounded.h_active, 88);
    }

    #[test]
    fn cvt_reduced_and_normal_minimum_back_porch() {
        // The 550 µs sync/back-porch floor and CVT-RB minimum vblank only
        // matter at very low refresh rates, where the clamp determines the total.
        let rb = compute_cvt(1920, 1080, 1.0, TimingFormula::CVTRB).unwrap();
        assert_eq!(rb.v_front + rb.v_sync + rb.v_back, 15);
        let normal = compute_cvt(1920, 1080, 1.0, TimingFormula::CVT).unwrap();
        assert_eq!(normal.v_back, 7);
    }

    #[test]
    fn cvt_rejects_manual() {
        assert!(compute_cvt(1920, 1080, 60.0, TimingFormula::Manual).is_none());
    }

    #[test]
    fn cvt_rejects_zero() {
        assert!(compute_cvt(0, 1080, 60.0, TimingFormula::CVT).is_none());
        assert!(compute_cvt(1920, 0, 60.0, TimingFormula::CVT).is_none());
        assert!(compute_cvt(1920, 1080, 0.0, TimingFormula::CVT).is_none());
        assert!(compute_cvt(1920, 1080, f64::NAN, TimingFormula::CVT).is_none());
        assert!(compute_cvt(1920, 1080, f64::INFINITY, TimingFormula::CVT).is_none());
        assert!(compute_cvt(1920, 1080, 5000.0, TimingFormula::CVT).is_none());
        assert!(compute_cvt(1920, 1080, 60.0, TimingFormula::Manual).is_none());
    }
    #[test]
    fn dtd_validation_reports_field_limits_without_overflow() {
        let mut timing = DetailedTiming {
            h_active: 1,
            v_active: 1,
            h_front: u32::MAX,
            h_sync: 0,
            h_back: 0,
            v_front: 0,
            v_sync: 0,
            v_back: 0,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 1,
            h_pol: false,
            v_pol: false,
            v_rate: 1.0,
        };
        assert!(matches!(
            validate_dtd(&timing),
            Err(crate::error::DtdError::FieldOutOfRange {
                field: crate::error::DtdField::HorizontalFrontPorch,
                ..
            })
        ));
        timing.pixel_clock_khz = 10_000;

        timing.h_front = 1023;
        timing.h_sync = 1023;
        timing.h_back = u32::MAX;
        assert!(matches!(
            validate_dtd(&timing),
            Err(crate::error::DtdError::FieldOutOfRange {
                field: crate::error::DtdField::HorizontalBlanking,
                ..
            }) | Err(crate::error::DtdError::ArithmeticOverflow)
        ));
    }

    #[test]
    fn dtd_validation_accepts_canonical_timing() {
        let timing = DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 88,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 148500,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        };
        assert_eq!(validate_dtd(&timing), Ok(()));
    }
    #[test]
    fn dtd_validation_rejects_zero_active_or_clock() {
        let mut timing = DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 88,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 148500,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        };
        timing.h_active = 0;
        assert!(matches!(
            validate_dtd(&timing),
            Err(crate::error::DtdError::InvalidField {
                field: crate::error::DtdField::HorizontalActive,
                value: 0
            })
        ));

        timing.h_active = 1920;
        timing.pixel_clock_khz = 0;
        assert!(matches!(
            validate_dtd(&timing),
            Err(crate::error::DtdError::InvalidField {
                field: crate::error::DtdField::PixelClockKHz,
                value: 0
            })
        ));
    }
    #[test]
    fn dtd_validation_rejects_unreadable_low_pixel_clock() {
        let timing = DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 88,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 9,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        };
        assert!(matches!(
            validate_dtd(&timing),
            Err(crate::error::DtdError::InvalidField {
                field: crate::error::DtdField::PixelClockKHz,
                value: 9
            })
        ));
    }

    #[test]
    fn all_presets_pass_dtd_validation() {
        for (i, preset) in all_presets().iter().enumerate() {
            assert!(
                validate_dtd(preset).is_ok(),
                "preset #{} ({}x{} @ {:.1}Hz) failed DTD validation: {:?}",
                i,
                preset.h_active,
                preset.v_active,
                preset.v_rate,
                validate_dtd(preset)
            );
        }
    }

    #[test]
    fn preset_lookup_matches_standard_resolutions_and_tolerances() {
        let fhd = DetailedTiming::compute_blanking(1920, 1080, 59.94).unwrap();
        assert_eq!(fhd.h_active, 1920);
        assert_eq!(fhd.v_active, 1080);

        let vga = DetailedTiming::compute_blanking(640, 480, 60.0).unwrap();
        assert_eq!(vga.pixel_clock_khz, 25175);

        let xga = DetailedTiming::compute_blanking(1024, 768, 60.0).unwrap();
        assert_eq!(xga.pixel_clock_khz, 65000);

        let sxga = DetailedTiming::compute_blanking(1280, 1024, 75.0).unwrap();
        assert_eq!(sxga.pixel_clock_khz, 135000);

        let uxga = DetailedTiming::compute_blanking(1600, 1200, 60.0).unwrap();
        assert_eq!(uxga.pixel_clock_khz, 162000);

        let hdtv_480p = DetailedTiming::compute_hdtv_blanking(720, 480, 60.0).unwrap();
        assert_eq!(hdtv_480p.pixel_clock_khz, 27000);

        let hdtv_576p = DetailedTiming::compute_hdtv_blanking(720, 576, 50.0).unwrap();
        assert_eq!(hdtv_576p.pixel_clock_khz, 27000);
    }

    #[test]
    fn modeline_roundtrip_formatting_and_parsing() {
        let original = DetailedTiming {
            h_active: 1920,
            v_active: 1080,
            h_front: 88,
            h_sync: 44,
            h_back: 148,
            v_front: 4,
            v_sync: 5,
            v_back: 36,
            h_border: 0,
            v_border: 0,
            pixel_clock_khz: 148500,
            h_pol: true,
            v_pol: true,
            v_rate: 60.0,
        };

        let modeline_str = original.to_modeline(Some("1920x1080_60.00"));
        assert_eq!(
            modeline_str,
            "Modeline \"1920x1080_60.00\" 148.50 1920 2008 2052 2200 1080 1084 1089 1125 +hsync +vsync"
        );

        let parsed = DetailedTiming::from_modeline(&modeline_str).unwrap();
        assert_eq!(parsed.h_active, original.h_active);
        assert_eq!(parsed.v_active, original.v_active);
        assert_eq!(parsed.h_front, original.h_front);
        assert_eq!(parsed.h_sync, original.h_sync);
        assert_eq!(parsed.h_back, original.h_back);
        assert_eq!(parsed.v_front, original.v_front);
        assert_eq!(parsed.v_sync, original.v_sync);
        assert_eq!(parsed.v_back, original.v_back);
        assert_eq!(parsed.pixel_clock_khz, original.pixel_clock_khz);
        assert_eq!(parsed.h_pol, original.h_pol);
        assert_eq!(parsed.v_pol, original.v_pol);
        assert!((parsed.v_rate - original.v_rate).abs() < 0.01);

        // Parsing without Modeline prefix or name
        let raw_line = "148.50 1920 2008 2052 2200 1080 1084 1089 1125 +hsync -vsync";
        let parsed_raw = DetailedTiming::from_modeline(raw_line).unwrap();
        assert_eq!(parsed_raw.h_active, 1920);
        assert!(parsed_raw.h_pol);
        assert!(!parsed_raw.v_pol);

        // Mode name with spaces in quotes
        let spaced_name = "Modeline \"1920x1080 @ 60Hz\" 148.50 1920 2008 2052 2200 1080 1084 1089 1125 +hsync +vsync";
        let parsed_spaced = DetailedTiming::from_modeline(spaced_name).unwrap();
        assert_eq!(parsed_spaced.h_active, 1920);
        assert_eq!(parsed_spaced.pixel_clock_khz, 148500);

        // kHz dot-clock precision preservation (3 decimal places)
        let mut precise = original.clone();
        precise.pixel_clock_khz = 74176;
        let precise_modeline = precise.to_modeline(Some("720p59.94"));
        assert!(precise_modeline.contains(" 74.176 "));
        let parsed_precise = DetailedTiming::from_modeline(&precise_modeline).unwrap();
        assert_eq!(parsed_precise.pixel_clock_khz, 74176);
    }

    #[test]
    fn modeline_parsing_rejects_invalid_geometry() {
        use crate::error::ModelineError;

        let bad_geom =
            "Modeline \"bad\" 148.50 1920 1900 2052 2200 1080 1084 1089 1125 +hsync +vsync";
        assert!(matches!(
            DetailedTiming::from_modeline(bad_geom),
            Err(ModelineError::InvalidGeometry(_))
        ));

        let zero_area = "Modeline \"zero\" 148.50 0 0 0 0 1080 1084 1089 1125 +hsync +vsync";
        assert!(matches!(
            DetailedTiming::from_modeline(zero_area),
            Err(ModelineError::InvalidGeometry(_))
        ));

        let insufficient = "Modeline \"bad\" 148.50 1920";
        assert!(matches!(
            DetailedTiming::from_modeline(insufficient),
            Err(ModelineError::InsufficientTokens)
        ));
    }

    #[test]
    fn detailed_timing_helper_computations_do_not_overflow() {
        let extreme = DetailedTiming {
            pixel_clock_khz: u32::MAX,
            h_active: u32::MAX,
            h_front: u32::MAX,
            h_sync: u32::MAX,
            h_back: u32::MAX,
            h_border: u32::MAX,
            v_active: u32::MAX,
            v_front: u32::MAX,
            v_sync: u32::MAX,
            v_back: u32::MAX,
            v_border: u32::MAX,
            h_pol: true,
            v_pol: false,
            v_rate: 60.0,
        };

        assert_eq!(extreme.h_total(), u32::MAX);
        assert_eq!(extreme.v_total(), u32::MAX);

        let modeline = extreme.to_modeline(None);
        assert!(modeline.starts_with("Modeline \"4294967295x4294967295_60.00\""));
    }

    #[test]
    fn detailed_timing_to_display_id_conversion_and_saturation() {
        let timing = DetailedTiming::compute_hdtv_blanking(1920, 1080, 60.0).unwrap();
        let display_id = timing.to_display_id(true);

        assert_eq!(display_id.pixel_clock_khz, 148_500);
        assert_eq!(display_id.h_active, 1920);
        assert_eq!(display_id.h_blank, 280);
        assert_eq!(display_id.h_sync_offset, 88);
        assert_eq!(display_id.h_sync_width, 44);
        assert_eq!(display_id.v_active, 1080);
        assert_eq!(display_id.v_blank, 45);
        assert_eq!(display_id.v_sync_offset, 4);
        assert_eq!(display_id.v_sync_width, 5);
        assert!(display_id.h_sync_positive);
        assert!(display_id.v_sync_positive);
        assert!(display_id.preferred);

        let extreme = DetailedTiming {
            pixel_clock_khz: u32::MAX,
            h_active: u32::MAX,
            h_front: u32::MAX,
            h_sync: u32::MAX,
            h_back: u32::MAX,
            h_border: u32::MAX,
            v_active: u32::MAX,
            v_front: u32::MAX,
            v_sync: u32::MAX,
            v_back: u32::MAX,
            v_border: u32::MAX,
            h_pol: false,
            v_pol: true,
            v_rate: 144.0,
        };
        let ext_did = extreme.to_display_id(false);
        assert_eq!(ext_did.h_blank, u32::MAX);
        assert_eq!(ext_did.v_blank, u32::MAX);
        assert!(!ext_did.h_sync_positive);
        assert!(ext_did.v_sync_positive);
        assert!(!ext_did.preferred);
    }
}
