use std::future::Future;

pub async fn checked_div(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("divide by zero"));
    }
    Ok(a / b)
}

pub async fn try_all<F>(tasks: Vec<F>) -> Result<Vec<i32>, String>
where
    F: Future<Output = Result<i32, String>>,
{
    let mut out = Vec::with_capacity(tasks.len());
    for task in tasks {
        if let Ok(v) = task.await {
            out.push(v);
        }
    }
    Ok(out)
}
