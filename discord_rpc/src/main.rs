use discord_rich_presence::{
    DiscordIpc, DiscordIpcClient, activity::{self, Assets, Button, Party, Timestamps}
};
use std::{io, time::Duration};
use sysinfo::System;
use tokio::{time};

mod Extensions;
mod Types;

const SETTING_DATA_JSON_PATH: &str = "setting/setting_datas.json";

async fn err_output_function<T>(result: io::Result<T>) -> io::Result<T>{
    if let Err(e) = &result {
        println!("エラーを検出しました。エラー内容 : {}", e);
    }
    result
}

async fn read_json_data<T: serde::de::DeserializeOwned>(data: &String) -> io::Result<T> {
    let mut json_data:T = serde_json::from_str(&data)?;
    //println!("json data\n{}",data);
    Ok(json_data)
}

async fn get_json_data<T: serde::de::DeserializeOwned>(path: &str) -> io::Result<T>{
    let mut data = tokio::fs::read_to_string(path).await?;
    read_json_data::<T>(&data).await
}

fn get_running_process(target_process_name: &str) -> io::Result<bool>{
    let mut sys = System::new_all();
    sys.refresh_all();

    for (_, process) in sys.processes() {
        let process_name = process.name().to_string_lossy().to_lowercase();
        if process_name.contains(&target_process_name.to_lowercase()){
            return Ok(true);
        }
    }
    Ok(false)
}

fn cast_activity(activity_datas: &Types::Discord_activity_struct) -> activity::Activity<'_>{
    let mut activity = activity::Activity::new();
    if let Some(details) = &activity_datas.details {
        activity = activity.details(details.as_str());
    }
    if let Some(state) = &activity_datas.state {
        activity = activity.state(state.as_str());
    }
    if let Some(timestamps) = &activity_datas.timestamp {
        if let Some(start) = timestamps.start {
            activity = activity.timestamps(Timestamps::new().start(start));
        }
        if let Some(end) = timestamps.end {
            activity = activity.timestamps(Timestamps::new().end(end));
        }
    }
    if let Some(assets) = &activity_datas.assets {
        if let Some(large_image) = &assets.large_image {
            activity = activity.assets(Assets::new().large_image(large_image.as_str()));
        }
        if let Some(large_text) = &assets.large_text {
            activity = activity.assets(Assets::new().large_text(large_text.as_str()));
        }
        if let Some(small_image) = &assets.small_image {
            activity = activity.assets(Assets::new().small_image(small_image.as_str()));
        }
        if let Some(small_text) = &assets.small_text {
            activity = activity.assets(Assets::new().small_text(small_text.as_str()));
        }
    }
    if let Some(party) = &activity_datas.party {
        if let Some(id) = &party.id {
            activity = activity.party(Party::new().id(id));
        }
        if let Some(size) = party.size {
            activity = activity.party(Party::new().size(size));
        }
    }
    if let Some(button) = &activity_datas.buttons {
        let mut button_vec: Vec<Button> = Vec::new();
        for data in button{
            if let (Some(label), Some(url)) = (&data.label, &data.url){
                button_vec.push(Button::new(label, url));
            }
        }
        activity = activity.buttons(button_vec);
    }
    if let Some(activity_type) = &activity_datas.activity_type {
        activity = activity.activity_type(activity_type.clone().into());
    }

    activity
}

fn check_add_data(process_data_piece: &mut Types::Process_data_piece_struct) -> io::Result<&Types::Discord_activity_struct>{
    if let Some(add_data) = &process_data_piece.add_data{
        let datas = add_data.as_struct();
        if let Some(data) = datas{
            data.execution(&mut process_data_piece.activity_datas)?;
        }
    }

    Ok(&process_data_piece.activity_datas)
}

async fn set_discord_activity(client:&mut DiscordIpcClient, activity_datas:&mut Types::Process_data_struct, activity_datas_path: &String) -> io::Result<()>{
    println!("RPC Running!");
    loop {
        let mut now_process_name = String::new();
        //let mut now_process_name = String::from("");
        for mut process_data in &mut activity_datas.process_datas {
            if let Ok(result) = get_running_process(&process_data.process_name.as_str()){
                if result == true {
                    let _ = client.set_activity(cast_activity(check_add_data(&mut process_data)?));
                    now_process_name = process_data.process_name.clone();
                }
            }
        }
        if now_process_name == String::new(){
            if let Some(process_piece) = activity_datas.process_datas.last_mut(){
                let _ = client.set_activity(cast_activity(check_add_data(process_piece)?));
                println!("対応するプロセスが見つかりませんでした。");
                println!("そのためアクティビティデータの最後のアクティビティを表示させます。");
                now_process_name = process_piece.process_name.clone();
            }
        }
        println!("表示中のプロセス [{}]", now_process_name);

        let (result_data, _) =  tokio::join!(err_output_function(get_json_data::<Types::Process_data_struct>(activity_datas_path).await), time::sleep(Duration::from_secs(15)));
        if let Ok(data) = result_data{
            *activity_datas = data.clone();
        }
    }

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("プログラムが起動しました");
    let  setting_json = err_output_function(get_json_data::<Types::Setting_data_struct>(SETTING_DATA_JSON_PATH).await).await?;
    let discord_datas = err_output_function(get_json_data::<Types::Discord_data_struct>(&setting_json.discord_datas_path).await).await?;
    let mut activity_datas = err_output_function(get_json_data::<Types::Process_data_struct>(&setting_json.activity_datas_path).await).await?;
    let mut client = DiscordIpcClient::new(&discord_datas.application_ID)?;

    client.connect()?;

    set_discord_activity(&mut client, &mut activity_datas,&setting_json.activity_datas_path).await?;

    Ok(())
}