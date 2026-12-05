use crate::SharedState;
use crate::list::get_scenario_info;
use crate::scenario::Scenario;
use crate::sockets::*;
use anyhow::Context;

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

    // 2. start reading messages from a local socket
    let _ = match listener(app_state).await {
        Ok(l) => l,
        Err(e) => return Err(e),
    };

    // 3. spawn a watcher that periodically reads state from memory -> executes the correct check.sh -> updates state -> wait a few seconds -> repeats it
    // this will be done in sockets.rs (i think)

    Ok(())
}
