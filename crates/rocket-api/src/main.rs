#[rocket::main]
async fn main() -> Result<(), rocket::Error> {
    let _rocket = rocket_api::rocket().launch().await?;
    Ok(())
}
