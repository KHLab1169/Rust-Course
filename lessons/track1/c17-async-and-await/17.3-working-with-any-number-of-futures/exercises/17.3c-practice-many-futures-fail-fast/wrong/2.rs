use std::future::Future;

pub async fn checked_div(a: i32, b: i32) -> Result<i32, String> {
    Ok(a.checked_div(b).unwrap_or(0))
}

pub async fn try_all<F>(tasks: Vec<F>) -> Result<Vec<i32>, String>
where
    F: Future<Output = Result<i32, String>>,
{
    let mut out = Vec::with_capacity(tasks.len());
    for task in tasks {
        out.push(task.await?);
    }
    Ok(out)
}
