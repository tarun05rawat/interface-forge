use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct InterfaceSpec {
    pub controllers: Vec<ControllerSpec>,
    pub signals: Vec<SignalSpec>,
}

#[derive(Debug, Deserialize)]
pub struct ControllerSpec {
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Deserialize)]
pub struct SignalSpec {
    pub name: String,
    pub controller: String,
    pub topic_id: u32,
    pub data_type: String,
    pub description: String,
}
