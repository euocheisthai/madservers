use crate::SharedState;
use crate::list::get_scenario_info;
use crate::scenario::Scenario;
use anyhow::Context;
use {interprocess::local_socket::prelude::*, std::os::unix::prelude::*};

pub async fn start(
    scenario_name: String,
    mut app_state: SharedState,
) -> anyhow::Result<(), anyhow::Error> {
    let scenario: Scenario = get_scenario_info(Some(&scenario_name))?
        .into_iter()
        .next()
        .context("no scenario was returned by the loader")?;

    // 1. save state to memory w the loaded scenario
    app_state.scenario = Some(scenario);
    // 2. read messages from a local socket
    setup_socket().await;
    // 3. spawn a watcher that periodically reads state from memory -> executes the correct check.sh -> updates state -> wait a few seconds -> repeats it

    Ok(())
}

async fn setup_socket() -> Result<(), Box<dyn std::error::Error>> {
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
    let conn = Stream::connect(name).await?;

    let mut sender = &conn;
    let mut recver = BufReader::new(&conn);

    let send = sender.write_all(b"Hello from client!\n");
    let recv = recver.read_line(&mut buffer);

    try_join!(send, recv)?;

    drop(recver);
    drop(conn);

    print!("Server answered: {buffer}");
    //{
    Ok(())
}

// -------
// fn load_scenario(scenario: Scenario, app_state: SharedState) {
//     // modify shared state here
// }

// fn watcher() {
//     // for checking shell script logic - something like this
//     // let status = Command::new("./check.sh")
//     //                      .arg("check")
//     //                      .status()
//     //                      .expect("some failure msg");

//     // match status.code() {
//     //     Some(code) => println!("Exited with status code: {}", code), // if 0 its ok, if anything else - nope
//     //     None       => println!("Process terminated by signal")
//     // }
// }
