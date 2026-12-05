use crate::sockets::*;

pub async fn hint() -> Result<(), Box<dyn std::error::Error>> {
    // grab the current scenario from the socket
    let s = match send_request_to_socket().await {
        Ok(op) => op,
        Err(e) => return Err(e),
    };
    // print out hints belonging to this scenario
    // ...
    Ok(())
}
