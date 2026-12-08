/*
* Design:
*   - Singleton; there's only one Node in a running system
*   - Methods, not globals. Helps e.g. in IDE auto-completion: seeing only meaningful methods, based on context.
*       In comparison, C API has everything as global functions, which is overwhelming.
*   - Application RTOS task does not know about the underlying Zigbee task. The application is based
*       on Embassy's 'async' for its own concurrency.
*   - Extended design: Instead of pouring everything under 'Node' (flat), we have *multiple source files*
*       (e.g. 'dt_ias_cie.rs') that are feature-based. For each source file, you should be able to tell
*       its focus, and stick to the focus. :)
*/
mod zigbee_task;

use zigbee_task::zigbee_task;

mod zigbee_dev;
pub(crate) use zigbee_dev::ZigbeeDev;

mod zigbee_guard;
pub(crate) use zigbee_guard::ZigbeeGuard;

mod node_api;
pub use node_api::*;

#[cfg(feature = "coordinator")]
mod commissioner;
#[cfg(feature = "coordinator")]
use commissioner::Commissioner;

//|#[cfg(feature = "router")]
//|mod feat_router;
//|#[cfg(feature = "router")]
//|pub use feat_router::*;

use embassy_sync::{
    channel::Channel,
};

// NOTE! 'CriticalSectionRawMutex' may be unnecessarily strict. 'ThreadModeRawMutex' is another,
//      looser, alternative, but (since 'embassy-executor' 0.9 update) available only via
//      'embassy-executor', i.e. requires a hardware specific implementation. tbd. Toy with this,
//      at some stable point, creating a channel in the *application* crate and passing it on to us.
//
//      Downsides:
//          - parameters like number of messages (currently, 10) should come from us.
//          - introduction of type parameters?
//
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;

use crate::{
    AddrMode,
    AppSignal,
    ClusterId,
    ReportConfig,
    Config,
    Error,
    EzbError,
    IeeeAddr,
    ZclEvent,
};

// Channel:
//  - fed by the Zigbee task (or ISR, not sure)
//  - consumed by the _application task_; async; lock for every call
//
static CHANNEL: Channel<CriticalSectionRawMutex, Payload, 10> = Channel::new();
    // tx: in 'zigbee_task'
    // rx: us, application task

const ZIGBEE_TASK_NAME: &str = "Zigbee_main";

#[derive(Debug, Clone)]
enum Payload {
    AppSignal(AppSignal),
    ZclEvent(ZclEvent)
}

// Help trait to set the bounds for 'Node::run_loop'
#[cfg(feature = "coordinator")]
pub(crate) trait NodeRunBounds: Sized + Commissioner {}
#[cfg(feature = "coordinator")]
impl<T: Sized + Commissioner> NodeRunBounds for T {}

#[cfg(not(feature = "coordinator"))]
pub(crate) trait NodeRunBounds: Sized {}
#[cfg(not(feature = "coordinator"))]
impl<T: Sized> NodeRunBounds for T {}

/**
* Provides access to the radio.
*
* A **singleton** - you can create only one and it has "endless" (static) lifespan.
*
* @thread Application RTOS thread, throughout.
*/
#[allow(async_fn_in_trait)]
pub(crate) trait Node {
    // Provided by application
    fn on_zcl_event(&mut self, zcl_event: ZclEvent);

    /**
    * Initialize the Zigbee side of things.
    *
    * Launches the task that receives Zigbee events, converts them to Rust-friendly structs, and
    * sends them over to us, the application task.
    */
    fn init(cfg: &'static Config) -> Result<(), crate::Error> where Self: Sized {

        let _handle = std::thread::Builder::new()
            .name(ZIGBEE_TASK_NAME.to_string())    // visible e.g. in FreeRTOS monitoring
            //.stack_size(ZIGBEE_TASK_STACK_SIZE)

            .spawn(move || zigbee_task(cfg))
            .map_err(|e| { Error::SpawnFailed(e) })?;

        Ok(())
    }

    /**
    * Run the event loop, passing Zigbee events from the channel (an implementation detail) to the
    * handlers.
    */
    async fn run_loop(mut self) -> !
    where Self: NodeRunBounds {
        let rx = CHANNEL.receiver();

        loop {
            let x = rx.receive().await;
            log::trace!("Received: {:?}", &x);

            match x {
                // Handling of APP signals is node type specific.
                //
                // The implementations may inform the application level about changes to the network.
                //
                Payload::AppSignal(x) =>  {
                    #[cfg(feature = "coordinator")]
                    commissioner::handle_app_signal(&mut self, x) .await;

                    #[cfg(not(feature = "coordinator"))]
                    { let _ = x; todo!() }  // router, end device
                },
                Payload::ZclEvent(x) => self.on_zcl_event(x)
            }
        }
    }
}
