//! Authored drawing standards applied to the shared drawing model before export.
//!
//! Values are in sheet millimetres. Exporters consume the same resolved layer styles,
//! so SVG, PDF and DXF cannot silently diverge.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Standards {
    /// Named layer overrides. Keys are stable drawing layer names (part, hidden, dims,
    /// centres, thin, hatch, furniture, etc.); unknown keys are retained for forward use.
    pub layers: BTreeMap<String, LayerStyle>,
    /// Shared dimension presentation, in sheet millimetres.
    pub dimensions: DimensionStyle,
    /// Font family/file identifiers are resolved by the host's font registry.
    pub fonts: FontStandards,
}
impl Standards {
    pub fn is_default(&self) -> bool { self == &Self::default() }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LayerStyle {
    pub colour: Option<[u8; 3]>,
    pub width_mm: Option<f64>,
    /// DXF lineweight in hundredths of a millimetre; -1 means BYLAYER is not permitted.
    pub dxf_lineweight: Option<i16>,
    pub pattern: Option<LinePattern>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinePattern { Solid, Dashed, Dotted, Chain, Phantom }
impl Default for LinePattern { fn default() -> Self { Self::Solid } }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DimensionStyle {
    pub text_height_mm: Option<f64>,
    pub arrow_size_mm: Option<f64>,
    pub extension_offset_mm: Option<f64>,
    pub extension_overshoot_mm: Option<f64>,
    pub dimension_gap_mm: Option<f64>,
    pub baseline_spacing_mm: Option<f64>,
    pub precision: Option<u8>,
    pub decimal_separator: DecimalSeparator,
    pub prefix: Option<String>,
    pub suffix: Option<String>,
    pub zero_suppression: ZeroSuppression,
}
impl Default for DimensionStyle {
    fn default() -> Self {
        Self { text_height_mm: None, arrow_size_mm: None, extension_offset_mm: None,
            extension_overshoot_mm: None, dimension_gap_mm: None, baseline_spacing_mm: None,
            precision: None, decimal_separator: DecimalSeparator::Dot, prefix: None,
            suffix: None, zero_suppression: ZeroSuppression::None }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecimalSeparator { #[default] Dot, Comma }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ZeroSuppression { #[default] None, Leading, Trailing, Both }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FontStandards {
    pub default_family: Option<String>,
    pub dimension_family: Option<String>,
    pub annotation_family: Option<String>,
    pub chinese_fallback: Option<String>,
    pub font_files: BTreeMap<String, String>,
}

/// Resolve the authored layer overrides on the shared drawing. This deliberately changes
/// the ink model, not merely exporter metadata.
pub fn apply(drawing: &mut crate::output::Drawing, standards: &Standards) {
    for layer in &mut drawing.layers {
        let Some(rule) = standards.layers.get(&layer.name) else { continue };
        if let Some(colour) = rule.colour { layer.style.colour = colour; }
        if let Some(width) = rule.width_mm.filter(|v| v.is_finite() && *v > 0.0) {
            layer.style.width = width;
        }
        if let Some(weight) = rule.dxf_lineweight.filter(|v| (0..=211).contains(v)) {
            layer.style.weight = weight;
        }
        if let Some(pattern) = rule.pattern {
            layer.style.dash = match pattern {
                LinePattern::Solid => None,
                LinePattern::Dashed => Some(&[3.0, 1.5]),
                LinePattern::Dotted => Some(&[0.2, 1.0]),
                LinePattern::Chain => Some(&[8.0, 1.5, 0.2, 1.5]),
                LinePattern::Phantom => Some(&[8.0, 1.5, 0.2, 1.5, 0.2, 1.5]),
            };
        }
    }
}
