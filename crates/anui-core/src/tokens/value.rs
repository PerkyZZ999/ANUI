//! Typed token values and their validation.

use crate::contract::{Diagnostic, Result};
use serde_json::Value as Json;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba(pub [u8; 4]);

impl Rgba {
    pub fn parse(hex: &str) -> Option<Rgba> {
        let h = hex.strip_prefix('#')?;
        if !h.is_ascii() || !(h.len() == 6 || h.len() == 8) {
            return None;
        }
        let mut out = [0, 0, 0, 255];
        for (i, o) in out.iter_mut().enumerate().take(h.len() / 2) {
            *o = u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).ok()?;
        }
        Some(Rgba(out))
    }

    /// Paint this color over an opaque background.
    pub fn over(self, under: Rgba) -> Rgba {
        let a = f64::from(self.0[3]) / 255.0;
        let mix = |i: usize| (f64::from(self.0[i]) * a + f64::from(under.0[i]) * (1.0 - a)).round() as u8;
        Rgba([mix(0), mix(1), mix(2), 255])
    }

    fn luminance(self) -> f64 {
        let c = |i: usize| {
            let v = f64::from(self.0[i]) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * c(0) + 0.7152 * c(1) + 0.0722 * c(2)
    }
}

/// WCAG 2 contrast ratio. A translucent text color is first painted on the background.
pub fn contrast(text: Rgba, on: Rgba) -> f64 {
    let (a, b) = (text.over(on).luminance(), on.luminance());
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShadowLayer {
    pub color: Rgba,
    pub x: f64,
    pub y: f64,
    pub blur: f64,
    pub spread: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextStyle {
    pub family: Vec<String>,
    /// Pixels.
    pub size: f64,
    pub weight: u16,
    pub letter_spacing: f64,
    /// Multiple of the size, as DTCG defines it.
    pub line_height: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Color(Rgba),
    /// Pixels. `rem` is converted at 16 pixels.
    Dimension(f64),
    /// Milliseconds.
    Duration(f64),
    Number(f64),
    FontFamily(Vec<String>),
    FontWeight(u16),
    CubicBezier([f64; 4]),
    Shadow(Vec<ShadowLayer>),
    Typography(TextStyle),
}

/// Parse a fully resolved `$value`. `at` is the token path, used in messages.
pub fn parse(kind: &str, v: &Json, at: &str) -> Result<Value> {
    let bad = |want: &str| -> crate::Error {
        Diagnostic::new("tokens.value", format!("invalid {kind}: expected {want}, found {v}")).subject(at).into()
    };
    let num = |v: &Json| v.as_f64().filter(|n| n.is_finite());
    Ok(match kind {
        "color" => {
            let rgb = v["components"].as_array().filter(|c| c.len() == 3 && v["colorSpace"] == "srgb");
            let rgb = rgb.ok_or_else(|| bad("an object with colorSpace `srgb` and 3 components"))?;
            let mut out = [0, 0, 0, 255];
            let alpha = match v.get("alpha") {
                None => Some(1.0),
                Some(a) => num(a),
            };
            for (o, c) in out.iter_mut().zip(rgb.iter().map(num).chain([alpha])) {
                let c = c.filter(|c| (0.0..=1.0).contains(c)).ok_or_else(|| bad("components and alpha from 0 to 1"))?;
                *o = (c * 255.0).round() as u8;
            }
            let color = Rgba(out);
            // `hex` is a fallback for tools without color space support; ours must agree with it.
            if let Some(hex) = v.get("hex") {
                let same = hex
                    .as_str()
                    .filter(|h| h.len() == 7)
                    .and_then(Rgba::parse)
                    .is_some_and(|h| h.0[..3] == color.0[..3]);
                if !same {
                    return Err(bad("`hex` to match the components"));
                }
            }
            Value::Color(color)
        }
        "dimension" => {
            let n = num(&v["value"]).ok_or_else(|| bad("an object with a numeric value and a unit"))?;
            Value::Dimension(match v["unit"].as_str() {
                Some("px") => n,
                Some("rem") => n * 16.0,
                _ => return Err(bad("unit `px` or `rem`")),
            })
        }
        "duration" => {
            let n = num(&v["value"]).ok_or_else(|| bad("an object with a numeric value and a unit"))?;
            Value::Duration(match v["unit"].as_str() {
                Some("ms") => n,
                Some("s") => n * 1000.0,
                _ => return Err(bad("unit `ms` or `s`")),
            })
        }
        "number" => Value::Number(num(v).ok_or_else(|| bad("a number"))?),
        "fontFamily" => {
            let names: Option<Vec<String>> = match v {
                Json::String(s) => Some(vec![s.clone()]),
                Json::Array(a) => a.iter().map(|x| x.as_str().map(String::from)).collect(),
                _ => None,
            };
            // Names end up inside quotes in generated code.
            let ok = |n: &String| !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || " -_".contains(c));
            Value::FontFamily(
                names.filter(|n| !n.is_empty() && n.iter().all(ok)).ok_or_else(|| bad("one or more font names"))?,
            )
        }
        "fontWeight" => {
            let n = match v {
                Json::Number(_) => num(v).filter(|n| (1.0..=1000.0).contains(n)).map(|n| n as u16),
                Json::String(s) => weight(s),
                _ => None,
            };
            Value::FontWeight(n.ok_or_else(|| bad("a number from 1 to 1000 or a named weight"))?)
        }
        "cubicBezier" => {
            let p: Option<Vec<f64>> = v.as_array().and_then(|a| a.iter().map(num).collect());
            let p: Option<[f64; 4]> = p.and_then(|p| p.try_into().ok());
            let ok = |p: &[f64; 4]| (0.0..=1.0).contains(&p[0]) && (0.0..=1.0).contains(&p[2]);
            Value::CubicBezier(p.filter(ok).ok_or_else(|| bad("four numbers, with x from 0 to 1"))?)
        }
        "shadow" => {
            let layers = v.as_array().map_or(std::slice::from_ref(v), Vec::as_slice);
            let layer = |l: &Json| -> Result<ShadowLayer> {
                let px = |k: &str| match parse("dimension", &l[k], at)? {
                    Value::Dimension(n) => Ok::<_, crate::Error>(n),
                    _ => unreachable!(),
                };
                let Value::Color(color) = parse("color", &l["color"], at)? else { unreachable!() };
                if l["inset"] == true {
                    return Err(Diagnostic::new("tokens.unsupported", "inset shadows are not supported")
                        .subject(at)
                        .into());
                }
                Ok(ShadowLayer {
                    color,
                    x: px("offsetX")?,
                    y: px("offsetY")?,
                    blur: px("blur")?,
                    spread: px("spread")?,
                })
            };
            Value::Shadow(layers.iter().map(layer).collect::<Result<_>>()?)
        }
        "typography" => {
            let part = |k: &str, kind: &str| parse(kind, &v[k], at);
            let (
                Value::FontFamily(family),
                Value::Dimension(size),
                Value::FontWeight(weight),
                Value::Dimension(letter_spacing),
                Value::Number(line_height),
            ) = (
                part("fontFamily", "fontFamily")?,
                part("fontSize", "dimension")?,
                part("fontWeight", "fontWeight")?,
                part("letterSpacing", "dimension")?,
                part("lineHeight", "number")?,
            )
            else {
                unreachable!()
            };
            Value::Typography(TextStyle { family, size, weight, letter_spacing, line_height })
        }
        other => {
            return Err(Diagnostic::new("tokens.unsupported", format!("token type `{other}` is not supported"))
                .subject(at)
                .fix(
                    "use color, dimension, duration, number, fontFamily, fontWeight, cubicBezier, shadow or typography",
                )
                .into());
        }
    })
}

fn weight(name: &str) -> Option<u16> {
    Some(match name {
        "thin" | "hairline" => 100,
        "extra-light" | "ultra-light" => 200,
        "light" => 300,
        "normal" | "regular" | "book" => 400,
        "medium" => 500,
        "semi-bold" | "demi-bold" => 600,
        "bold" => 700,
        "extra-bold" | "ultra-bold" => 800,
        "black" | "heavy" => 900,
        "extra-black" | "ultra-black" => 950,
        _ => return None,
    })
}
