use ezb_node_raw::{
    esp_zigbee_launch_mainloop,
    esp_zigbee_start,
    ezb_app_signal_add_handler,
    ezb_app_signal_get_params,
    ezb_app_signal_get_type,
    ezb_app_signal_t,
    ezb_zcl_core_action_callback_id_e,
    ezb_zcl_core_action_callback_id_t,
    ezb_zcl_core_action_handler_register,
};
use log;

use crate::{
    AppSignal,
    Config,
    EspError,
    EzbError,
    ZclEvent,
    ZigbeeDev,
    config_views::{
        ConfigAccess,
        EndpointCreator,
    },
    zcl_event::ZclParseError,
};

// 'false' for now, to keep similarity with C examples.
const AUTO_START: bool = false;

/**
 * Separate, background FreeRTOS task for interacting with the
 * 'esp_zigbee_lib' callbacks (C side).
 *
 * @note Corresponds closely with C samples' 'esp_zigbee_stack_main_task'.
 */
// tbd. !! try doing initialization outside of the Zigbee task (if that works,
// it allows better      error management than here). e.g. a 'zigbee_spawn()'
// that runs within the application task.
//
pub(crate) fn zigbee_task(cfg: &'static Config) -> ! {
    //    esp_zigbee_config_t config = ESP_ZIGBEE_DEFAULT_CONFIG();
    // ^-- Creating '&'static Config' corresponds to this

    log::info!("Zigbee task launched");

    //    ESP_ERROR_CHECK(esp_zigbee_init(&config));
    //
    //    esp_zigbee_setup_commissioning()
    //      ...
    //      ESP_ERROR_CHECK(ezb_app_signal_add_handler(esp_zigbee_app_signal_handler));
    {
        let ca: ConfigAccess = cfg.into();
        ca.init().unwrap();

        log::trace!("ezb_app_signal_add_handler");
        EzbError::wrap(unsafe { ezb_app_signal_add_handler(Some(app_signal_handler)) }).unwrap();
        // Rust note: Rust has a strict "never-null" rule for function pointers.
        // This causes FFI      (the Rust/C interface) to require use of
        // 'Option<&fn>'.
    }

    log::info!(
        "Going to set up the device and {} endpoint(s)",
        cfg.endpoints.len()
    );

    // ESP_ERROR_CHECK(esp_zigbee_create_zha_color_dimmable_light_device());
    //      // just a sample what C does. Below code does more, because it's
    // general in nature.
    {
        let endpoint_cfg: EndpointCreator = cfg.into();

        // Create all the endpoints, and the device descriptor. Register the
        // descriptor.
        //
        let _dev = ZigbeeDev::new(endpoint_cfg).unwrap();

        // C 'esp_zigbee_create_zha_color_dimmable_light_device()' also ties the
        // ZCL handler:
        //
        // ezb_zcl_core_action_handler_register(esp_zigbee_zcl_core_action_handler);
        //
        let () = unsafe {
            ezb_zcl_core_action_handler_register(Some(zcl_action_handler));
        };
    }

    //    ESP_ERROR_CHECK(esp_zigbee_start(false));
    //    esp_zigbee_launch_mainloop();
    {
        // tbd. When exactly should we use auto-start 'true'/'false'?  Now
        // keeping as-is in C examples (color-dimmable-light).
        //
        EspError::wrap(unsafe { esp_zigbee_start(AUTO_START) }).unwrap();

        log::trace!("esp_zigbee_launch_mainloop");
        EspError::wrap(unsafe { esp_zigbee_launch_mainloop() }).unwrap();
    }
    unreachable!()

    //    esp_zigbee_deinit();
    //
    //     vTaskDelete(NULL);
}

/**
 * Handler for Zigbee APP signals.
 *
 * @todo Is this called as an interrupt routine, or a normal one? Affects
 * the choice of Mutex       for guarding the 'Channel'. ISR: Critical...;
 * normal C code: ThreadModeRawMutex (from 'embassy_executor').
 */
// typedef void *ezb_app_signal_t;
// typedef uint16_t ezb_app_signal_type_t;
#[unsafe(no_mangle)]
extern "C" fn app_signal_handler(p_app_signal: *const ezb_app_signal_t) -> bool {
    let p_type = unsafe { ezb_app_signal_get_type(p_app_signal) };
    let p_params = unsafe { ezb_app_signal_get_params(p_app_signal) };

    let Some(sig) = AppSignal::from(p_type, p_params) else {
        log::error!("Unexpected app signal: {}, {:?}", p_type, p_params);
        return false;
    };

    log::debug!("Received: {}", sig);

    let tx = super::CHANNEL.sender();

    if let Err(err) = tx.try_send(super::Payload::AppSignal(sig)) {
        log::error!(
            "[internal] Failure in channel, likely full ('AppSignal' skipped!!): {:?}",
            err
        );
        return false; // not handled (could also say "handled"; this should not really be allowed to happen)
    }

    // todo: 'true' is from C examples, but we will need a mechanism for the
    // application to declare the logic, when      messages should be marked
    // as handled, when skipped. #revisit
    true
}

// ezb_zcl_core_action_callback_t
extern "C" fn zcl_action_handler(
    action_id: ezb_zcl_core_action_callback_id_t, /* u32 */
    msg: *mut ::core::ffi::c_void,
) {
    // Note: It's possible the '.out' field of 'msg' would need to be written.
    // .. #later

    let Some(action_e) = ezb_zcl_core_action_callback_id_e::parse(action_id) else {
        log::error!("Unexpected ZCL core action (skipped): {}", action_id);
        return;
    };

    let ev = match ZclEvent::parse(action_e, msg) {
        Ok(ev) => ev,
        Err(ZclParseError::Unsupported) => {
            log::info!("ZCL core action not supported (skipped): {}", action_e);
            return;
        }
        Err(ZclParseError::Malformed) => {
            log::error!(
                "Failed to parse ZCL core action (skipped; bad data?): {}",
                action_e
            );
            return;
        }
    };

    let tx = super::CHANNEL.sender();

    if let Err(err) = tx.try_send(super::Payload::ZclEvent(ev)) {
        log::error!(
            "[internal] Failure in channel; 'ZclEvent' skipped: {:?}",
            err
        );
        return;
    }
}
