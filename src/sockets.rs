use crate::{SharedState, State};

pub async fn listener(mut app_state: SharedState) -> Result<(), Box<dyn std::error::Error>> {
    use {
        interprocess::local_socket::{
            GenericFilePath, ListenerOptions,
            tokio::{Stream, prelude::*},
        },
        std::io,
        tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    };

    let printname = "/tmp/madservers.sock";
    let name = printname.to_fs_name::<GenericFilePath>()?;

    let listener = match ListenerOptions::new()
        .try_overwrite(true)
        .name(name)
        .create_tokio()
    {
        Err(e) if e.kind() == io::ErrorKind::AddrInUse => {
            eprintln!(
                "Error: could not start server because the socket file is \
                occupied. Please check if {printname} is in use by another \
                process and try again."
            );
            return Err(e.into());
        }
        x => x?,
    };

    eprintln!("Server running at {printname}");

    loop {
        let conn = match listener.accept().await {
            Ok(c) => c,
            Err(e) => {
                eprintln!("There was an error with an incoming connection: {e}");
                continue;
            }
        };

        if let Err(e) = handle_conn(conn, &mut app_state).await {
            eprintln!("Error while handling connection: {e}");
        }
    }

    // receives the server’s end of one accepted client connection, do meaningful stuff here
    async fn handle_conn(conn: Stream, app_state: &mut SharedState) -> io::Result<()> {
        let mut receiver = BufReader::new(&conn);
        let mut sender = &conn;

        let mut buffer = String::with_capacity(128); // 1

        receiver.read_line(&mut buffer).await?;
        let mut response = match buffer.trim() {
            "ping" => "pong".to_string(),
            "getstate" => serde_json::to_string(app_state)?,
            _ => "blah blah".to_string(),
        };
        response.push('\n');
        sender.write_all(response.as_bytes()).await?;

        drop(conn);

        println!("Client says: {buffer}");
        Ok(())
    }
}

// ----------- client side!!!
pub async fn send_request_to_socket(action: &str) -> Result<String, Box<dyn std::error::Error>> {
    use {
        interprocess::local_socket::{
            GenericFilePath,
            tokio::{Stream, prelude::*},
        },
        tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    };
    let name = "/tmp/madservers.sock".to_fs_name::<GenericFilePath>()?;
    let conn = Stream::connect(name).await?;
    let mut sender = &conn;

    let request = format!("{action}\n");
    sender.write_all(request.as_bytes()).await?;

    // read what the server responded with
    let mut receiver = BufReader::new(&conn);
    let mut buffer = String::with_capacity(128);
    if receiver.read_line(&mut buffer).await? == 0 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::UnexpectedEof,
            "server closed the connection without a response",
        )
        .into());
    }

    drop(receiver);
    drop(conn);

    Ok(buffer)
}

pub async fn get_state() -> Result<State, Box<dyn std::error::Error>> {
    let response = send_request_to_socket("getstate").await?;
    let state: State = serde_json::from_str(&response)?;
    Ok(state)
}
