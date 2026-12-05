use crate::SharedState;
use crate::list::get_scenario_info;
use crate::scenario::Scenario;
use anyhow::Context;
use {interprocess::local_socket::prelude::*, std::os::unix::prelude::*};
use crate::sockets::*;

pub async fn start(
    scenario_name: String,
    mut app_state: SharedState,
) -> Result<(), Box<dyn std::error::Error>> {
    let scenario: Scenario = get_scenario_info(Some(&scenario_name))?
        .into_iter()
        .next()
        .context("no scenario was returned by the loader")?;

    // 1. save state to memory w the loaded scenario
    app_state.scenario = Some(scenario);

    // 2. read messages from a local socket
    let l = match listener().await {
        Ok(l) => l,
        Err(e) => return Err(e),
    };

    // to be moved to a function from check/hint/reset - anything that will modify the state after a scenario is started
    let s = match send_request_to_socket().await {
        Ok(op) => op,
        Err(e) => return Err(e),
    };

    // 3. spawn a watcher that periodically reads state from memory -> executes the correct check.sh -> updates state -> wait a few seconds -> repeats it

    Ok(())
}
