use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;

#[derive(Debug, Deserialize, Serialize)]
pub struct CommandDefinition {
    pub action: String,
    pub payload: PayloadDefinition,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type")]
pub enum PayloadDefinition {
    #[serde(rename = "simple")]
    Simple { value: String },

    #[serde(rename = "structured")]
    Structured { fields: HashMap<String, FieldDefinition> },
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type")]
pub enum FieldDefinition {
    #[serde(rename = "static")]
    Static { value: serde_yaml::Value },

    #[serde(rename = "parameter")]
    Parameter {
        name: String,
        #[serde(default)]
        data_type: DataType,
        #[serde(default)]
        required: bool,
        #[serde(default)]
        default: Option<serde_yaml::Value>,
    },
}

#[derive(Debug, Deserialize, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DataType {
    #[default]
    String,
    Integer,
    Float,
    Boolean,
}

#[derive(Debug, Deserialize)]
pub struct CommandsFile {
    pub commands: HashMap<String, CommandDefinition>,
}

pub struct YamlCommandParser {
    commands: HashMap<String, CommandDefinition>,
}

impl YamlCommandParser {
    pub fn from_file(path: &str) -> Result<Self> {
        let content = fs::read_to_string(path)
            .context(format!("Failed to read commands file: {}", path))?;

        let commands_file: CommandsFile = serde_yaml::from_str(&content)
            .context("Failed to parse YAML")?;

        Ok(Self {
            commands: commands_file.commands,
        })
    }

    pub fn build_command(
        &self,
        command_name: &str,
        params: &[(String, String)],
    ) -> Result<Value> {
        let cmd_def = self
            .commands
            .get(command_name)
            .ok_or_else(|| anyhow!("Command '{}' not found in commands file", command_name))?;

        let params_map: HashMap<String, String> = params.iter().cloned().collect();

        let payload = match &cmd_def.payload {
            PayloadDefinition::Simple { value } => {
                // Simple string payload
                json!(value)
            }
            PayloadDefinition::Structured { fields } => {
                let mut payload_obj = serde_json::Map::new();

                for (field_name, field_def) in fields {
                    let value = match field_def {
                        FieldDefinition::Static { value } => {
                            yaml_to_json(value)?
                        }
                        FieldDefinition::Parameter {
                            name,
                            data_type,
                            required,
                            default,
                        } => {
                            if let Some(param_value) = params_map.get(name) {
                                self.convert_param(param_value, data_type)?
                            } else if let Some(default_val) = default {
                                yaml_to_json(default_val)?
                            } else if *required {
                                return Err(anyhow!(
                                    "Required parameter '{}' not provided",
                                    name
                                ));
                            } else {
                                continue;
                            }
                        }
                    };

                    payload_obj.insert(field_name.clone(), value);
                }

                Value::Object(payload_obj)
            }
        };

        Ok(json!({
            "action": cmd_def.action,
            "payload": payload
        }))
    }

    fn convert_param(&self, value: &str, data_type: &DataType) -> Result<Value> {
        match data_type {
            DataType::String => Ok(json!(value)),
            DataType::Integer => {
                let int_val: i64 = value.parse()
                    .context(format!("Failed to parse '{}' as integer", value))?;
                Ok(json!(int_val))
            }
            DataType::Float => {
                let float_val: f64 = value.parse()
                    .context(format!("Failed to parse '{}' as float", value))?;
                Ok(json!(float_val))
            }
            DataType::Boolean => {
                let bool_val: bool = value.parse()
                    .context(format!("Failed to parse '{}' as boolean", value))?;
                Ok(json!(bool_val))
            }
        }
    }
}

fn yaml_to_json(yaml_value: &serde_yaml::Value) -> Result<Value> {
    let json_str = serde_json::to_string(&yaml_value)
        .context("Failed to convert YAML to JSON")?;
    serde_json::from_str(&json_str).context("Failed to parse JSON")
}