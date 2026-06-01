use std::fmt::format;

use discord_rich_presence::activity::Timestamps;
use serde::{Deserialize, forward_to_deserialize_any};
use chrono::{DateTime, Datelike, Local, NaiveDateTime, Utc};

use crate::Types;

pub trait Execution{
    fn execution(&self, activity_data:&mut Types::Discord_activity_struct) -> std::io::Result<()>;
}

#[derive(Deserialize, Debug, Clone)]
pub struct Sample{
    text: Option<String>,
}
impl Execution for Sample{
    fn execution(&self, activity_data:&mut Types::Discord_activity_struct) -> std::io::Result<()> {
        if let Some(text) = &self.text{
            println!("サンプルが呼ばれました。取得した文字列 : {}", text);
        }
        Ok(())
    }
}

#[derive(Deserialize, Debug, Clone)]
pub struct My_Life_struct{
    Start_Life: Option<i64>,
    Life_Time_Display: Option<bool>,
    Lv_Display: Option<bool>,
    Exp_Display: Option<bool>,
    Year_barth: Option<i32>,
    Month_barth: Option<u32>,
    Day_barth: Option<u32>,
}
impl Execution for My_Life_struct{
    fn execution(&self, activity_data:&mut Types::Discord_activity_struct) -> std::io::Result<()> {
        if let Some(start_life) = self.Start_Life{
            let mut display_state = String::new();
            let now = chrono::Local::now();
            let year = now.year();

            let mut max_day = if (year % 4 == 0) && ((year % 100 != 0) || (year % 400 == 0)){
                366
            }
            else{
                365
            };
            
            let mut days:i64 = if let (Some(life_month), Some(life_day)) = (self.Month_barth, self.Day_barth){
                let today = Local::now().date_naive();
                let toyear= today.year();
                if let Some(start_of_year) = chrono::NaiveDate::from_ymd_opt(toyear - 1, life_month, life_day){
                    (today - start_of_year).num_days()
                }
                else{
                    0
                }
            }
            else{
                0
            };
            
            if let (Some(life_month), Some(life_day)) = (self.Month_barth, self.Day_barth){
                let today = Local::now().date_naive();
                let toyear= today.year();
                if let Some(start_of_year) = chrono::NaiveDate::from_ymd_opt(toyear - 1, life_month, life_day){
                    days = (today - start_of_year).num_days();
                }
            }
            if let Some(time_display) = self.Life_Time_Display{
                if time_display {
                    activity_data.timestamp = Some(Types::Discord_activity_timestanp_struct { start: self.Start_Life, end: (if let Some(time) = &activity_data.timestamp {time.end} else {None}) });
                    if let Some(timestamps) = &mut activity_data.timestamp{
                        timestamps.start = self.Start_Life;
                    }
                }
            }
            if let (Some(lv_display), Some(life_year)) = (self.Lv_Display, self.Year_barth){
                if lv_display {
                    let ago = year - life_year - 1 + ((days as i32) / max_day);
                    display_state = format!("Lv : {}", ago);
                }
            }
            if let Some(exp_display)= self.Exp_Display{
                if exp_display {
                    display_state += &format!(" (Exp : {}/{})",  (days % (max_day as i64)), max_day);
                }
            }
            activity_data.state = Some(display_state);
        }
        Ok(())
    }
}

#[derive(Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "data")]
pub enum Add_data{
    Sample(Sample),
    My_Life(My_Life_struct),
}
impl Add_data{
    pub fn as_struct(&self) -> Option<Box<dyn Execution>>{
        match self {
            Add_data::Sample(sample) => Some(Box::new(sample.clone())),
            Add_data::My_Life(Mylife) => Some(Box::new(Mylife.clone())),
            _ => None,
        }
    }
}