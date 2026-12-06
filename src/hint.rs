use crate::sockets::*;

pub async fn hint() -> Result<(), Box<dyn std::error::Error>> {
    let app_state = get_state().await?;
    // ...
    Ok(())
}
