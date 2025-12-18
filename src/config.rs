use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProjectConfig {
    pub name: String,
    pub bundle_id: String,
    pub package_name: String,
    pub platforms: Vec<String>,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            name: "MyExpoApp".to_string(),
            bundle_id: "com.mycompany.myexpoapp".to_string(),
            package_name: "com.mycompany.myexpoapp".to_string(),
            platforms: vec!["ios".to_string(), "android".to_string(), "web".to_string()],
        }
    }
}

impl ProjectConfig {
    pub fn project_dir(&self) -> String {
        format!("/Users/chanwooahn/Documents/dev/ts/rn-expo-dev-manual-dev/{}", self.name)
    }
}
