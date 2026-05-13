
fn get_jumps(start_id:i32, destination_id:i32) -> i32 {

}

fn max_unit(ship_cap : u32, type_id : i32, system_id : i32 ) -> i32 {

}

fn calculate_efficiency(current_location: i32, buy_location: i32, sell_location: i32, ship_cap: i32,
                        type_id: i32, buy_price: f32, sell_price: f32) {
    let travel_1 = get_jumps(current_location, buy_location);
    let travel_2 = get_jumps(buy_location, sell_location);

    let total_jumps = travel_1 + travel_2;
    let unit_profit = sell_price - buy_price;

    // 注意：這裡 max_unit 回傳 i32，unit_profit 是 f32，相乘要轉換型別
    let max_units = max_unit(ship_cap, type_id, buy_location);
    let total_profit = unit_profit * (max_units as f32);

    // 防止除以 0 的崩潰
    let efficiency = if total_jumps > 0 {
        total_profit / (total_jumps as f32)
    } else {
        total_profit // 或者 0.0
    };

    println!("每跳收益: {}", efficiency);
}