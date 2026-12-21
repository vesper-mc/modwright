use serde_json::{Map, Value};

use crate::error::{AppError, AppResult};
use crate::project::ModSide;

const SIDE_KEYS: [&str; 3] = ["mixins", "client", "server"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixinSide {
    Common,
    Client,
    Server,
}

impl MixinSide {
    pub fn as_json_key(self) -> &'static str {
        match self {
            Self::Common => "mixins",
            Self::Client => "client",
            Self::Server => "server",
        }
    }

    pub fn from_mod_side(side: ModSide) -> Self {
        match side {
            ModSide::Client => Self::Client,
            ModSide::Server => Self::Server,
            ModSide::Both => Self::Common,
        }
    }
}

pub fn add_mixin(content: &str, mixin_name: &str, side: MixinSide) -> AppResult<String> {
    let mut root: Value = serde_json::from_str(content)
        .map_err(|err| AppError::user(format!("Invalid mixins.json: {err}")))?;
    let Some(map) = root.as_object_mut() else {
        return Err(AppError::user(
            "Invalid mixins.json: root value must be a JSON object.",
        ));
    };

    for key in SIDE_KEYS {
        let Some(entry) = map.get(key) else {
            continue;
        };
        let Some(items) = entry.as_array() else {
            return Err(AppError::user(format!(
                "Invalid mixins.json: '{key}' must be an array."
            )));
        };
        if items.iter().any(|item| item.as_str() == Some(mixin_name)) {
            return Err(AppError::user(format!(
                "Mixin '{mixin_name}' is already registered under '{key}'."
            )));
        }
    }

    let target_key = side.as_json_key();
    if let Some(items) = map.get_mut(target_key).and_then(Value::as_array_mut) {
        items.push(Value::String(mixin_name.to_string()));
    } else {
        let original = std::mem::take(map);
        *map = insert_before_injectors(
            original,
            target_key.to_string(),
            Value::Array(vec![Value::String(mixin_name.to_string())]),
        );
    }

    let mut rendered = serde_json::to_string_pretty(&root)
        .map_err(|err| AppError::internal(format!("failed to serialize mixins.json: {err}")))?;
    rendered.push('\n');
    Ok(rendered)
}

fn insert_before_injectors(
    original: Map<String, Value>,
    new_key: String,
    new_value: Value,
) -> Map<String, Value> {
    let mut rebuilt = Map::with_capacity(original.len() + 1);
    let mut pending = Some((new_key, new_value));
    for (key, value) in original {
        if key == "injectors"
            && let Some((pending_key, pending_value)) = pending.take()
        {
            rebuilt.insert(pending_key, pending_value);
        }

        rebuilt.insert(key, value);
    }

    if let Some((pending_key, pending_value)) = pending {
        rebuilt.insert(pending_key, pending_value);
    }

    rebuilt
}
