fn parse_setting(line: &str) -> Result<(String, u32), String> {
    let Some((key, value)) = line.split_once('=') else {
        return Err(format!("{line:?}: expected key=value"));
    };
    let Ok(number) = value.trim().parse::<u32>() else {
        return Err(format!("{line:?}: value is not a number"));
    };
    Ok((key.trim().to_string(), number))           // happy path, no nesting
}

fn main() {
    let mut width = None;
    for line in ["width = 80", "height", "depth = deep", "margin=4"] {
        match parse_setting(line) {
            Ok((key, value)) => {
                if key == "width" {
                    width = Some(value);
                }
            }
            Err(e) => println!("skipped {e}"),
        }
    }
    if let Some(width) = width {
        println!("width is set to {width}");
    } else {
        println!("no width");
    }

    let mut todo = vec!["write tests", "fix bug", "review PR"];
    while let Some(task) = todo.pop() {
        println!("doing: {task}");
    }
}