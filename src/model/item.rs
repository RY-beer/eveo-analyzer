use serde::Deserialize;

use crate::model::map::Region;
use crate::model::model::NameLanguages;

#[derive(Deserialize, Debug)]
pub struct Item {
    _key: Option<i32>,
    name : Option<NameLanguages>,
    vol : Option<f32>,
}

impl Item {
    pub fn new(id: Option<i32>, name: Option<String>, vol: Option<f32>) -> Self {
        Self {
            _key: Some(id.unwrap_or(0)),
            name: Some(NameLanguages::new("".to_string())),
            vol: Some(vol.unwrap_or(0.0)),
        }
    }

    pub fn id(&self) -> i32 {
        self._key.unwrap()
    }

    pub fn name(&self) -> &str {
        if let Some(n) = self.name.as_ref() {
            n.get_name()
        } else {
            "Unknown"
        }
    }

    pub fn vol(&self) -> f32 {
        self.vol.unwrap()
    }
}

pub struct Offer {
    m_item : Item,
    price : f64,
    qty : i32,
}

fn init() {

}

fn get_items() {

}