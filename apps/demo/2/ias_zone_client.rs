use core::ops::ControlFlow;

use ezb_node::{
    AppSignal,
    AuthStatus,
    BdbMode,
    BdbStatus,
    ClusterId,
    IasZoneEnrollResponse,
    IeeeAddr,
    JoinWindowSecs,
    Node,
    NodeApi,
    NodeApiIasCie,
    ReportConfig,
    ReportableChange,
    ZclAttr,
    ZclAttrReadResp,
    ZclEvent,
    ZclValue,
};
use ezb_node::config::DeviceType;

#[path = ".conf.rs"]
mod cfg;

/// Zone ID we give to the (only) enrolled sensor.
const ZONE_ID: u8 = 0;

/**
* Handle a single ZCL event, from IAS CIE point of view.
*/
fn handle_event(api: &NodeApi, ev: &ZclEvent) -> ControlFlow<()> {
    use ZclEvent::*;

    match ev {
        IasZoneEnrollReq { ref header, zone_type, manuf_code, .. } => {
            log::info!("Zone Enroll Request: zone type {:#06x}, manufacturer {:#06x}; accepting as zone {}",
                zone_type, manuf_code, ZONE_ID);

            api.ias_zone_enroll_response(header, ZONE_ID, IasZoneEnrollResponse::Success)
                .unwrap_or_else(|e| log::error!("Failed to send Zone Enroll Response: {}", e));

            ControlFlow::Break()
        },

        IasZoneStatusChangeNotif { zone_status, zone_id, .. } => {
            // Bits (ZCL spec): 0 = alarm1 (e.g. open), 2 = tamper, 3 = battery low
            let open = zone_status & 0x0001 != 0;
            let tamper = zone_status & 0x0004 != 0;
            let battery_low = zone_status & 0x0008 != 0;

            log::info!("Zone {}: {}{}{} (zone status {:#06x})", zone_id,
                if open {"OPEN"} else {"closed"},
                if tamper {", TAMPER"} else {""},
                if battery_low {", battery low"} else {""},
                zone_status
            );
            ControlFlow::Break()
        },

        _ => ControlFlow::Continue()
    }
}
