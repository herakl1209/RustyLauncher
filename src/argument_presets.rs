use std::ops::{RangeFrom, RangeInclusive};

use serde::Deserialize;

use crate::{META_SERVER, error::Error, profiles::ArgumentKind};

#[derive(Deserialize, Debug, Clone)]
pub struct ArgumentPreset {
    pub requirements: Requirements,
    pub preset: Preset,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Requirements {
    pub bin: Option<String>,
    pub platforms: Vec<String>,
    pub java_version: Option<RequiredVersion<u16>>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum RequiredVersion<T>
where
    T: PartialOrd,
{
    From(RangeFrom<T>),
    Between(RangeInclusive<T>),
}

impl<T> RequiredVersion<T>
where
    T: PartialOrd,
{
    pub fn contains(&self, value: &T) -> bool {
        match self {
            Self::From(range_from) => range_from.contains(value),
            Self::Between(range_inclusive) => range_inclusive.contains(value),
        }
    }
}

#[derive(Deserialize, Debug, Clone)]
pub struct Preset {
    pub arguments: Vec<String>,
    pub kind: ArgumentKind,
    pub display_name: String,
}

pub async fn get_argument_presets(client: &reqwest::Client) -> Result<Vec<ArgumentPreset>, Error> {
    Ok(client
        .get(format!("{META_SERVER}/presets.json"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}
