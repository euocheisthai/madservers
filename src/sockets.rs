use crate::SharedState;

pub async fn listener(mut app_state: SharedState) -> Result<(), Box<dyn std::error::Error>> {
    use {
        interprocess::local_socket::{
            GenericFilePath, ListenerOptions,
            tokio::{Stream, prelude::*},
        },
        std::io,
        tokio::{
            io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
            try_join,
        },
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
        let mut recver = BufReader::new(&conn);
        let mut sender = &conn;

        let mut buffer = String::with_capacity(128);

        let send = sender.write_all(b"Hello from server!\n"); // this needs to be replaced w meaningful operations
        let recv = recver.read_line(&mut buffer); // reads into the provided buffer
        // let _ = receiver.read_line(&mut buffer); // reads into the provided buffer
        // let response: &str = match buffer.trim() {
        //     "ping" => "pong\n",
        //     "hint" => "Hints are not implemented yet\n",
        //     "check" => "Checking is not implemented yet\n",
        //     _ => "blah blah\n",
        // };
        // sender.write_all(response.as_bytes()).await?;

        try_join!(recv, send)?;

        drop(conn);

        // read_line keeps the line feed at the end.
        print!("Client says: {buffer}");
        Ok(())
    }
}

// ----------- client side!!!
pub async fn send_request_to_socket() -> Result<(), Box<dyn std::error::Error>> {
    use {
        interprocess::local_socket::{
            GenericFilePath,
            tokio::{Stream, prelude::*},
        },
        tokio::{
            io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
            try_join,
        },
    };
    let name = "/tmp/madservers.sock".to_fs_name::<GenericFilePath>()?;
    let mut buffer = String::with_capacity(128);
    let conn = Stream::connect(name).await?; // this is client side connecting to an existing server, so i need a server side socker setup too, from where i'll be serving messages and state

    let mut sender = &conn;
    let mut receiver = BufReader::new(&conn);

    let send = sender.write_all(b"Hello from client!\n"); // send a meaningful command instead of a greeting

    let recv = receiver.read_line(&mut buffer);
    try_join!(send, recv)?;

    drop(receiver);
    drop(conn);

    println!("Server says: {buffer}");
    //{
    Ok(())
}
