use plugin_toolkit::serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(crate = "plugin_toolkit::serde")]
pub struct Contribution {
    pub name: String,
    pub body: String,
    pub origin: String,
}
