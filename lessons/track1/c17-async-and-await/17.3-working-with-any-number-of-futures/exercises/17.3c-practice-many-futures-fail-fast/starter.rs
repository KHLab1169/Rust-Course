use std::future::Future;

pub async fn checked_div(a: i32, b: i32) -> Result<i32, String> {
    todo!()
}

pub async fn try_all<F>(tasks: Vec<F>) -> Result<Vec<i32>, String>
where
    F: Future<Output = Result<i32, String>>,
{
    todo!()
}
