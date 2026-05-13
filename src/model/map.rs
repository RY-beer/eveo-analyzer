
use serde::Deserialize;
use crate::model::model::{NameLanguages};

#[derive(Debug, Clone, serde::Deserialize, PartialEq)]
pub struct Region {
    _key: Option<i32>,
    name: Option<NameLanguages>,
}

impl Region {
    pub fn new(id: Option<i32>, name: Option<String>) -> Self {
        Self {
            _key: Some(id.unwrap_or(0)),
            name: Some(NameLanguages::new("".to_string())),
        }
    }

    pub fn get_id(&self) -> i32 {
        self._key.unwrap()
    }

    pub fn get_name(&self) -> &str {
        if let Some(n) = self.name.as_ref() {
            n.get_name()
        } else {
            "Unknown"
        }
    }

    pub fn set_id(&mut self, id: i32) {
        self._key = Some(id);
    }

    pub fn set_name(&mut self, l_name: String) {
        self.name = Some(NameLanguages::new(l_name));
    }
}

#[derive(Deserialize, Debug)]
pub struct SolarSystem {
    _key: Option<i32>,
    name : Option<NameLanguages>,
    neighbors: Option<Vec<i32>>,
    #[serde(rename = "regionID")]
    region_id: Option<i32>,
}

impl SolarSystem {
    pub fn new(id: Option<i32>, name: Option<String>, neighbors: Option<Vec<i32>>, r_id: Option<i32>) -> Self {
        Self {
            _key: Some(id.unwrap_or(0)),
            name: Some(NameLanguages::new("".to_string())),
            neighbors: Some(neighbors.unwrap_or(Vec::new())),
            region_id: Some(r_id.unwrap_or(0)),
        }
    }

    pub fn get_id(&self) -> i32 {
        self._key.unwrap()
    }

    pub fn get_name(&self) -> &str {
        if let Some(n) = self.name.as_ref() {
            n.get_name()
        } else {
            "Unknown"
        }
    }

    pub fn get_region_id(&self) -> i32 {
        self.region_id.unwrap()
    }
}

#[derive(Debug, Deserialize)]
pub struct Station {
    _key: Option<i32>,
    #[serde(rename = "celestialIndex", default = "Station::default_index")]
    celestial_index: Option<i32>,
    #[serde(rename = "solarSystemID")]
    solar_system_id: Option<i32>,
    #[serde(default)]
    name : Option<NameLanguages>,
}

impl Station {
    pub fn new(id: Option<i32>, name: Option<String>, index: Option<i32>, system: Option<i32>) -> Self {
        Self {
            _key: Some(id.unwrap_or(0)),
            name: Some(NameLanguages::new("".to_string())),
            celestial_index: Some(index.unwrap_or(0)),
            solar_system_id: Some(system.unwrap_or(0)),
        }
    }

    fn default_index() -> Option<i32> {
        Some(1)
    }

    pub fn id(&self) -> i32 {
        self._key.unwrap()
    }

    pub fn get_name(&self) -> &str {
        if let Some(n) = self.name.as_ref() {
            n.get_name()
        } else {
            "Unknown"
        }
    }

    pub fn set_name(&mut self, new_name: &str) {
        self.name = Some(NameLanguages {
            en: new_name.to_string(),
        });
    }

    pub fn index(&self) -> i32 {
        self.celestial_index.unwrap()
    }

    pub fn system_id(&self) -> i32 {
        self.solar_system_id.unwrap()
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct mapStargates {
    _key: Option<i32>,
    #[serde(rename = "celestialIndex", default = "Station::default_index")]
    celestial_index: Option<i32>,
    #[serde(rename = "solarSystemID")]
    solar_system_id: Option<i32>,
    #[serde(default)]
    name : Option<NameLanguages>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Stargate {
    #[serde(rename = "_key")]
    pub id: Option<i32>,
    #[serde(rename = "solarSystemID")]
    pub from_system_id: Option<i32>,
    pub destination: Option<StargateDestination>,
}

impl Stargate {
    pub fn new(id: Option<i32>, position_id: Option<i32>, destination: Option<StargateDestination>) -> Self {
        Self {
            id: id,
            from_system_id: Some(id.unwrap_or(0)),
            destination: destination,
        }
    }

    pub fn get_id(&self) -> i32 {
        self.id.unwrap()
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct StargateDestination {
    #[serde(rename = "solarSystemID")]
    pub to_system_id: Option<i32>, // 這裡可以順手把名字改得更直覺
}

impl StargateDestination {
    pub fn new(id: Option<i32>) -> Self {
        Self {
            to_system_id: Some(id.unwrap_or(0)),
        }
    }

    pub fn get_id(&self) -> i32 {
        self.to_system_id.unwrap()
    }
}