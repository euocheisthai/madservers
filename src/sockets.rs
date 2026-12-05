pub async fn listener() -> Result<(), Box<dyn std::error::Error>> {
    use {
        interprocess::local_socket::{
            GenericNamespaced, ListenerOptions,
            tokio::{Stream, prelude::*},
        },
        std::io,
        tokio::{
            io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
            try_join,
        },
    };

    // receives the server’s end of one accepted client connection
    async fn handle_conn(conn: Stream) -> io::Result<()> {
        let mut recver = BufReader::new(&conn);
        let mut sender = &conn;

        let mut buffer = String::with_capacity(128);

        let send = sender.write_all(b"Hello from server!\n");
        let recv = recver.read_line(&mut buffer);

        try_join!(recv, send)?;

        drop(conn);

        // read_line keeps the line feed at the end.
        print!("Client answered: {buffer}");
        Ok(())
    }

    let printname = "/tmp/madservers.sock";
    let name = printname.to_ns_name::<GenericNamespaced>()?;

    let listener = match ListenerOptions::new().name(name).create_tokio() {
        Err(e) if e.kind() == io::ErrorKind::AddrInUse => {
            // use the .try_overwrite(true) listener option to try to replace the socket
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

        // multiple clients could be processed simultaneously
        tokio::spawn(async move {
            if let Err(e) = handle_conn(conn).await {
                eprintln!("Error while handling connection: {e}");
            }
        });
    }
}

// ----------- client side!!!
pub async fn send_request_to_socket() -> Result<(), Box<dyn std::error::Error>> {
    use {
        interprocess::local_socket::{
            GenericFilePath, GenericNamespaced,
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

    let send = sender.write_all(b"Hello from client!\n");
    let recv = receiver.read_line(&mut buffer); // reads into the provided buffer

    try_join!(send, recv)?;

    drop(receiver);
    drop(conn);

    println!("Server answered: {buffer}");
    //{
    Ok(())
}
