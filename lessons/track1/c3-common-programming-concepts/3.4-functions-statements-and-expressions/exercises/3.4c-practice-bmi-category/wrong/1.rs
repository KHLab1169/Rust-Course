fn bmi(weight_kg: f64, height_m: f64) -> f64 {
    weight_kg / (height_m * height_m)
}

fn bmi_category(weight_kg: f64, height_m: f64) -> &'static str {
    let value = bmi(weight_kg, height_m);
    if value < 18.5 {
        "underweight"
    } else if value <= 25.0 {
        "normal"
    } else if value < 30.0 {
        "overweight"
    } else {
        "obese"
    }
}
