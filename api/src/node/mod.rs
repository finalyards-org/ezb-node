/*
 * Design:
 *   - Singleton; there's only one Node in a running system
 *   - Methods, not globals. Helps e.g. in IDE auto-completion: seeing only
 *     meaningful methods, based on context. In comparison, C API has
 *     everything as global functions, which is overwhelming.
 *   - Application RTOS task does not know about the underlying Zigbee task.
 *     The application is based on Embassy's 'async' for its own concurrency.
 *   - Extended design: Instead of pouring everything under 'Node' (flat), we
 *     have *multiple source files* (e.g. 'dt_ias_cie.rs') that are
 *     feature-based. For each source file, you should be able to tell its
 *     focus, and stick to the focus. :)
 */
mod zigbee_task;

use zigbee_task::zigbee_task;

mod zigbee_dev;
pub(crate) use zigbee_dev::ZigbeeDev;

mod zigbee_guard;
pub(crate) use zigbee_guard::ZigbeeGuard;

mod node_api;
use embassy_sync::{
    blocking_mutex::raw::CriticalSectionRawMutex,
    channel::Channel,
};
pub use node_api::*;

use crate::{
    AddrMode,
    AppSignal,
    ClusterId,
    Config,
    Error,
    EzbError,
    IeeeAddr,
    ReportConfig,
    ZclEvent,
};

// Channel:
//  - fed by the Zigbee task
//  - consumed by the _application task_; async; lock for every call
//  - the two are different RTOS threads -> 'CriticalSectionRawMutex'
//
static CHANNEL: Channel<CriticalSectionRawMutex, Payload, 10> = Channel::new();
// tx: in 'zigbee_task'
// rx: us, application task

const ZIGBEE_TASK_NAME: &str = "Zigbee_main";

#[derive(Debug, Clone)]
enum Payload {
    AppSignal(AppSignal),
    ZclEvent(ZclEvent),
}

/**
 * Provides access to the radio.
 *
 * A **singleton** - you can create only one and it has "endless" (static)
 * lifespan.
 *
 * @thread Application RTOS thread, throughout.
 *
 * @note An application can base all their code on 'Node' (and 'NodeApi')
 * traits.       Or.. it can use the 'extras::*' for:
 *       - commissioning logic, for a coordinator
 *       - ...{ tbd. appends once more extras available }
 */
#[allow(async_fn_in_trait)]
pub trait Node {
    // Provided by application
    async fn on_app_signal(&mut self, sig: AppSignal);
    fn on_zcl_event(&mut self, zcl_event: ZclEvent);

    /**
     * Initialize the Zigbee side of things.
     *
     * Launches the task that receives Zigbee events, converts them to
     * Rust-friendly structs, and sends them over to us, the application
     * task.
     */
    fn init(cfg: &'static Config) -> Result<(), crate::Error>
    where
        Self: Sized,
    {
        let _handle = std::thread::Builder::new()
            .name(ZIGBEE_TASK_NAME.to_string()) // visible e.g. in FreeRTOS monitoring
            //.stack_size(ZIGBEE_TASK_STACK_SIZE)
            .spawn(move || zigbee_task(cfg))
            .map_err(|e| Error::SpawnFailed(e))?;

        Ok(())
    }

    /**
     * Run the event loop, for a generic 'Node' (any role).
     */
    async fn run_loop(mut self) -> !
    where
        Self: Sized,
    {
        let rx = CHANNEL.receiver();

        loop {
            let x = rx.receive().await;

            match x {
                // Handling of APP signals is node type specific.
                //
                // The implementations may inform the application level about changes to the
                // network.
                Payload::AppSignal(x) => {
                    self.on_app_signal(x).await;
                }
                Payload::ZclEvent(x) => {
                    self.on_zcl_event(x);
                }
            }
        }
    }
}
