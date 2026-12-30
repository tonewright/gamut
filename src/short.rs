// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! How a table is kept short: a colour as the web writes it, and a list up to where the rest repeats its last.

use toml::Value;

use crate::light;

/// Writes a material's field.
pub(crate) fn field(mut value: Value) -> String {
    // Colours first: a list of five numbers cut to three would look like one.
    shorten(&mut value);
    if let (None, Value::Array(slots)) = (colour(&value), &mut value) {
        while matches!(&slots[..], [.., a, b] if a == b) {
            slots.pop();
        }
    }
    line(&value)
}

fn shorten(value: &mut Value) {
    if let Some([r, g, b]) = colour(value).and_then(light::web) {
        *value = Value::String(format!("#{r:02x}{g:02x}{b:02x}"));
        return;
    }
    each(value, shorten);
}

/// Turns the web colours in a value back into linear light.
pub(crate) fn lengthen(value: &mut Value) {
    match value {
        Value::String(text) => {
            if let Some(colour) = web(text) {
                *value = Value::Array(colour.map(|v| Value::Float(light::decoded(v).into())).to_vec());
            }
        }
        _ => each(value, lengthen),
    }
}

fn each(value: &mut Value, change: fn(&mut Value)) {
    match value {
        Value::Array(all) => all.iter_mut().for_each(change),
        Value::Table(all) => all.iter_mut().for_each(|(_, one)| change(one)),
        _ => {}
    }
}

fn colour(value: &Value) -> Option<[f32; 3]> {
    match value.as_array()?.as_slice() {
        [r, g, b] => Some([r.as_float()? as f32, g.as_float()? as f32, b.as_float()? as f32]),
        _ => None,
    }
}

fn web(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let [_, r, g, b] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
    Some([r, g, b])
}

/// Whether every number in a value is one that a renderer can use.
pub(crate) fn sound(value: &Value) -> bool {
    match value {
        Value::Float(v) => v.is_finite() && *v >= 0.0,
        Value::Array(all) => all.iter().all(sound),
        Value::Table(all) => all.iter().all(|(_, one)| sound(one)),
        _ => true,
    }
}

fn line(value: &Value) -> String {
    let joined = |all: Vec<String>| all.join(", ");
    match value {
        // A number was an f32, whose own digits are fewer.
        Value::Float(v) => format!("{:?}", *v as f32),
        Value::Array(all) => format!("[{}]", joined(all.iter().map(line).collect())),
        Value::Table(all) => format!("{{ {} }}", joined(all.iter().map(|(name, one)| format!("{name} = {}", line(one))).collect())),
        other => other.to_string(),
    }
}
