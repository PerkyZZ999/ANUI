//! Design tokens: a documented subset of DTCG 2025.10, compiled to CSS, QML and Rust.
//!
//! Tokens in the top-level group `primitive` are raw material. They are never exported, so
//! components can only use semantic tokens.

mod emit;
mod resolve;
mod value;

pub use emit::{FileOutput, emit};
pub use value::{Rgba, ShadowLayer, TextStyle, Value, contrast};

use crate::contract::{Diagnostic, Error, Result};
use std::collections::BTreeMap;
use std::path::Path;

pub const PRIVATE_GROUP: &str = "primitive";
/// Our key inside DTCG `$extensions`.
pub const EXTENSION: &str = "dev.anui";

/// One exported token. `path` uses the source's names, for example `color.accent`.
#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub path: String,
    pub value: Value,
}

/// A choice such as theme or density, with only the tokens each choice changes.
#[derive(Clone, Debug)]
pub struct Axis {
    pub name: String,
    pub default: String,
    /// Other contexts, each with its differences from the default.
    pub variants: Vec<(String, Vec<Token>)>,
}

/// Every theme of one resolver document.
#[derive(Clone, Debug)]
pub struct TokenSet {
    /// All tokens with every axis at its default, in source order.
    pub base: Vec<Token>,
    pub axes: Vec<Axis>,
    pub contrast: Vec<ContrastPair>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContrastPair {
    pub text: String,
    pub on: String,
    pub min: f64,
}

/// Measured contrast of one pair in one theme.
#[derive(Clone, Debug, serde::Serialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContrastResult {
    pub theme: String,
    pub text: String,
    pub on: String,
    pub ratio: f64,
    pub min: f64,
    pub pass: bool,
}

pub fn load(resolver: &Path) -> Result<TokenSet> {
    let doc = resolve::Resolver::load(resolver)?;
    let defaults = doc.defaults();
    let base = doc.tokens(&defaults)?;
    let mut axes = vec![];
    let mut owner: BTreeMap<String, String> = BTreeMap::new();
    let mut problems = vec![];
    for m in &doc.modifiers {
        let mut variants = vec![];
        for context in m.contexts.iter().map(|c| &c.0).filter(|c| **c != m.default) {
            let mut input = defaults.clone();
            input.insert(m.name.clone(), context.clone());
            let tokens = doc.tokens(&input)?;
            if tokens.iter().map(|t| &t.path).ne(base.iter().map(|t| &t.path)) {
                problems.push(
                    Diagnostic::new(
                        "tokens.shape",
                        format!("`{context}` does not define the same tokens as `{}`", m.default),
                    )
                    .subject(&m.name)
                    .fix("define every token in the default context; other contexts only override values"),
                );
                continue;
            }
            let changed: Vec<_> = tokens.into_iter().zip(&base).filter(|(t, b)| t != *b).map(|(t, _)| t).collect();
            for t in &changed {
                if let Some(other) = owner.insert(t.path.clone(), m.name.clone()).filter(|o| *o != m.name) {
                    problems.push(
                        Diagnostic::new("tokens.overlap", format!("changed by both `{other}` and `{}`", m.name))
                            .subject(&t.path)
                            .fix("let each token depend on one modifier only"),
                    );
                }
            }
            variants.push((context.clone(), changed));
        }
        axes.push(Axis { name: m.name.clone(), default: m.default.clone(), variants });
    }
    if !problems.is_empty() {
        return Err(Error(problems));
    }
    Ok(TokenSet { base, axes, contrast: doc.contrast })
}

impl TokenSet {
    /// Value of a token with one axis moved to a context.
    pub fn get(&self, path: &str, axis: &str, context: &str) -> Option<&Value> {
        self.axes
            .iter()
            .filter(|a| a.name == axis)
            .flat_map(|a| &a.variants)
            .filter(|(c, _)| c == context)
            .flat_map(|(_, t)| t)
            .chain(&self.base)
            .find(|t| t.path == path)
            .map(|t| &t.value)
    }

    /// Check every declared pair in every context of every axis.
    pub fn check_contrast(&self) -> Result<Vec<ContrastResult>> {
        let mut out = vec![];
        let mut problems = vec![];
        for axis in &self.axes {
            for context in std::iter::once(&axis.default).chain(axis.variants.iter().map(|v| &v.0)) {
                for pair in &self.contrast {
                    let mut color = |path: &str| match self.get(path, &axis.name, context) {
                        Some(Value::Color(c)) => Some(*c),
                        _ => {
                            problems.push(
                                Diagnostic::new("tokens.contrast", "contrast pair names no color token").subject(path),
                            );
                            None
                        }
                    };
                    let (Some(text), Some(on)) = (color(&pair.text), color(&pair.on)) else { continue };
                    let ratio = contrast(text, on);
                    // Compare the exact ratio: 4.497 is not 4.5.
                    let result = ContrastResult {
                        theme: format!("{}={context}", axis.name),
                        text: pair.text.clone(),
                        on: pair.on.clone(),
                        ratio: (ratio * 100.0).floor() / 100.0,
                        min: pair.min,
                        pass: ratio >= pair.min,
                    };
                    out.push(result);
                }
            }
        }
        if problems.is_empty() { Ok(out) } else { Err(Error(problems)) }
    }
}

#[cfg(test)]
mod tests;
