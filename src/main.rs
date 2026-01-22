use std::io;

use kakeibo_app::services;

const FILE_PATH: &str = "store/data.json";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut service_type = String::new();
    println!("実行したい内容を入力してください(0: 登録, 1:集計): ");
    io::stdin()
        .read_line(&mut service_type)
        .expect("入力エラー");
    let service_type: u8 = service_type.trim().parse().expect("数値で入力してください");

    // 入力のバリデーション
    services::validate::InputValidator::validate_service_type(service_type)?;

    if service_type == 0 {
        services::register::run(FILE_PATH);
    } else if service_type == 1 {
        println!("集計サービス");
    } else {
        println!("無効な入力です。0または1を入力してください。");
    }
    Ok(())
}
