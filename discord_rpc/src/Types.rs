use discord_rich_presence::{
    DiscordIpc, DiscordIpcClient, activity
};
use serde::Deserialize;

use crate::Extensions;

#[derive(Deserialize, Debug)]
pub struct Discord_data_struct{
    pub application_ID : String,
}

#[derive(Deserialize, Debug)]
pub struct Setting_data_struct{
    pub discord_datas_path:String,
    pub activity_datas_path:String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Discord_activity_assets_struct{
    pub large_image: Option<String>,
    pub large_text: Option<String>,
    pub small_image: Option<String>,
    pub small_text: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Discord_activity_party_struct{
    pub id: Option<String>,
    pub size: Option<[i32; 2]>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Discord_activity_buttons_struct{
    pub label: Option<String>,
    pub url: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Discord_activity_timestanp_struct{
    pub start: Option<i64>,
    pub end: Option<i64>,
}

#[derive(Deserialize, Debug, Clone)]
pub enum Discord_activity_type_struct{
    Playing = 0,
    Listening = 2,
    Watching = 3,
    Competing = 5,
}
impl From<Discord_activity_type_struct> for activity::ActivityType{
    fn from(value: Discord_activity_type_struct) -> Self {
        match value {
            Discord_activity_type_struct::Playing => activity::ActivityType::Playing,
            Discord_activity_type_struct::Listening => activity::ActivityType::Listening,
            Discord_activity_type_struct::Watching => activity::ActivityType::Watching,
            Discord_activity_type_struct::Competing => activity::ActivityType::Competing,
        }
    }
}

#[derive(Deserialize, Debug, Clone)]
pub struct Discord_activity_struct{
    pub details: Option<String>,
    pub state: Option<String>,
    pub timestamp: Option<Discord_activity_timestanp_struct>,
    pub assets: Option<Discord_activity_assets_struct>,
    pub party: Option<Discord_activity_party_struct>,
    pub buttons: Option<Vec<Discord_activity_buttons_struct>>,
    pub activity_type: Option<Discord_activity_type_struct>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Process_data_piece_struct{
    pub process_name:String,
    pub activity_datas:Discord_activity_struct,
    pub add_data:Option<Extensions::Add_data>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Process_data_struct{
    pub process_datas: Vec<Process_data_piece_struct>,
}
