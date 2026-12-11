/*
 * Based on:
 *   - "Color dimmable light" example of 'esp-zigbee-sdk' v.2.0
 *       -> https://github.com/espressif/esp-zigbee-sdk/tree/main/examples/home_automation_devices/color_dimmable_light
 */
use embassy_executor::Spawner;
use esp_idf_svc::{
    nvs::EspDefaultNvsPartition,
    sys::link_patches,
};
use ezb_node::Node;
use ezb_node_apps::set_panic_hook;

/**
 * The entry point.
 *
 * The main thread runs the application. Part/most of it happens within the '[...]Coordinator'
 * methods, which are called within the application (main) thread.
 */
#[embassy_executor::main]
async fn main(spawner: Spawner) {
    // 'esp-idf-sys' needs it. See https://github.com/esp-rs/esp-idf-template/issues/71
    link_patches();

    set_panic_hook();

    // Logging
    {
        // Steer by 'RUST_LOG' env.var. (info is default)
        esp_idf_svc::log::init_from_env();

        log::info!("TESTING 1");
        log::debug!("TESTING 2");
        log::trace!("TESTING 3");
    }

    // Initialize the flash.
    {
        let partition = EspDefaultNvsPartition::take()
            .unwrap_or_else(|e| panic!("Initialization of flash failed: {:?}", e));

        core::mem::forget(partition);
    }

    spawner.spawn(node_task().unwrap_or_else(|e| panic!("spawn failed: {:?}", e)));

    // Processing happens in the background.
    loop {
        embassy_time::Timer::after_secs(1).await;
    }
}

#[embassy_executor::task]
async fn node_task() -> ! {
    let zb_node = my_coordinator::LightCoordinator::new()
        .unwrap_or_else(|e| panic!("Failed to initialize the Zigbee node: {:?}", e));

    log::debug!("Starting zigbee node");

    zb_node.run_loop().await;
}

#[path = ".conf.rs"]
mod cfg;

mod my_coordinator {
    use ezb_node::{
        Commissioner,
        CommissioningEvent,
        Node,
        ZclEvent,
    };

    pub(crate) struct LightCoordinator;

    impl LightCoordinator {
        pub fn new() -> Result<Self, ezb_node::Error> {
            let () = <Self as Node>::init(super::cfg::get())?;
            Ok(Self {})
        }
    }

    impl Commissioner for LightCoordinator {
        /// Informed
        fn on_commissioning(&mut self, ev: CommissioningEvent) {
            log::info!("on_commissioning({:?})", ev);
        }

        /**
         * Run the received ZCL event through our logic.
         */
        fn on_zcl_event(&mut self, ev: ZclEvent) {
            use ZclEvent::*;

            // Obs.!
            //      We might want to know more about failed events. If so, the C
            // side has 'CommonInfo'.      We can pass an 'Either'
            // here (instead of 'Result', that gives wrong vibes).
            //
            match ev {
                SetAttrValue { .. } => {
                    todo!();

                    //set_attr_value(message);  // i.e. steer the light (color,
                    // intensity, on/off)
                }
                DefaultResp { err, .. } => {
                    //ezb_zcl_cmd_default_rsp_message_t *default_rsp =
                    // (ezb_zcl_cmd_default_rsp_message_t *)message;
                    log::info!(
                        "Received ZCL Default Response, status: {}",
                        match err {
                            Some(e) => e.to_string(),
                            None => "success".into(),
                        }
                    );
                }
                _ => {
                    log::warn!("ZCL Core Action: {:?}", ev);
                }
            }
        }
    }
}
