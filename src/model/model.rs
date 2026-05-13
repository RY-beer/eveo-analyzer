use serde::Deserialize;

#[derive(Deserialize, Debug, Clone, PartialEq)] // 加上 Clone 方便在不同地方傳遞
pub struct NameLanguages {
    pub en: String,
}

impl NameLanguages{
    pub fn new(en: String) -> Self {
        Self {
            en: en,
        }
    }

    pub fn get_name(&self) -> &str {
        &self.en
    }

    pub fn set_name(&mut self, l_name: String) {
        self.en = l_name;
    }
}