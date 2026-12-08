use std::ops::ControlFlow;
use {

};
use ezb_node::{NodeApi, ZclEvent};

/// Battery reporting intervals.
///
/// Note: While studying a sensor's battery behaviour, you may want to shorten these. The sensor
///     keeps the configuration (in its non-volatile memory) until it's re-joined.
///
pub const BATTERY_REPORT_MIN: Duration = Duration::from_secs(1 * _HOUR_SECS);
pub const BATTERY_REPORT_MAX: Duration = Duration::from_secs(12 * _HOUR_SECS);

const _HOUR_SECS: u64 = 60 * 60;

/// Power Configuration (0x0001) attributes of the sensor.
//
// Proven on Wise CCT591011; these _are_ ZCL specified, right? @claude
const ATTR_BATTERY_VOLTAGE: u16 = 0x0020;       // uint8, 100 mV
const ATTR_BATTERY_PERCENTAGE: u16 = 0x0021;    // uint8, 0.5 %

<<
<<

/**
* Handle a single ZCL event, from PowerConfig point of view.
*/
fn handle_event(api: &NodeApi, ev: &ZclEvent) -> ControlFlow<()> {
    use ZclEvent::*;

    match ev {
        // Do we need to check any?
        _ => {
            ControlFlow::Continue()
        }
    }
}

// tbd. move to library; PowerConfig
/**
* Get the sensor to report its battery level (Power Configuration cluster) to us, and read the current values.
*
* Done once, after enrollment.
*/
fn setup_battery_reporting(api: &impl NodeApi, short_addr: u16, ieee: IeeeAddr) {
    let my_ep = Self::my_ias_cie_ep();

    // 1. Bind: reports go to the destinations in the sensor's binding table.
    api.bind_to_us(short_addr, ieee, SENSOR_EP, ClusterId::PowerConfig, my_ep)
        .unwrap_or_else(|e| log::error!("Failed to send Bind Request: {}", e));

    // 2. Configure reporting.
    let records = [ATTR_BATTERY_VOLTAGE, ATTR_BATTERY_PERCENTAGE].map(|attr_id| ReportConfig {
        attr_id,
        min_secs: BATTERY_REPORT_MIN_SECS,
        max_secs: BATTERY_REPORT_MAX_SECS,
        change: ReportableChange::U8(if attr_id == ATTR_BATTERY_VOLTAGE { 1 /*100 mV*/ } else { 2 /*1 %*/ }),
    });
    api.configure_reporting(short_addr, SENSOR_EP, my_ep, ClusterId::PowerConfig, &records)
        .unwrap_or_else(|e| log::error!("Failed to send Configure Reporting: {}", e));

    // 3. Read the current values (also tells which of the attributes the sensor supports).
    api.read_attributes(short_addr, SENSOR_EP, my_ep, ClusterId::PowerConfig, &[ATTR_BATTERY_VOLTAGE, ATTR_BATTERY_PERCENTAGE])
        .unwrap_or_else(|e| log::error!("Failed to send Read Attributes: {}", e));
}
