use std::ops::ControlFlow;

use ezb_node::{
    ClusterId,
    IeeeAddr,
    NodeApi,
    ReportConfig,
    ReportableChange,
    ReportMinInterval,
    ReportMaxInterval,
    ZclEvent,
};

use super::wiser_sensor::WISER_SENSOR_EP as SENSOR_EP;

/// Battery reporting intervals.
///
/// Note: While studying a sensor's battery behaviour, you may want to shorten these. The sensor
///     keeps the configuration (in its non-volatile memory) until it's re-joined.
///
const BATTERY_REPORT_MIN: ReportMinInterval = ReportMinInterval::parse_secs(1 * _HOUR_SECS).unwrap();
const BATTERY_REPORT_MAX: ReportMaxInterval = ReportMaxInterval::parse_secs(12 * _HOUR_SECS).unwrap();

const _HOUR_SECS: u16 = 60 * 60;

/// Power Configuration (0x0001) attributes of the sensor.
//
// Proven on Wise CCT591011; these _are_ ZCL specified, right? @claude
//  tbd. Provide them on the 'api' level; add a spec reference.
const ATTR_BATTERY_VOLTAGE: u16 = 0x0020;       // uint8, 100 mV
const ATTR_BATTERY_PERCENTAGE: u16 = 0x0021;    // uint8, 0.5 %

pub trait PowerConfigClient : NodeApi {
    /**
    * Handle a single ZCL event, from PowerConfig point of view.
    */
    fn handle_zcl_event(api: &impl NodeApi, ev: &ZclEvent) -> ControlFlow<()> {
        //use ZclEvent::*;

        match ev {
            // Do we need to check any?
            _ => {
                ControlFlow::Continue(())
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
        let my_ep = super::my_ias_cie_ep();

        // Bind so that we get the reports
        api.bind_to_us(short_addr, ieee, SENSOR_EP, ClusterId::PowerConfig, my_ep)
            .unwrap_or_else(|e| log::error!("Failed to send Bind Request: {}", e));

        // Configure reporting
        let records = [ATTR_BATTERY_VOLTAGE, ATTR_BATTERY_PERCENTAGE].map(|attr_id| ReportConfig {
            attr_id,
            min_interval: BATTERY_REPORT_MIN,
            max_interval: BATTERY_REPORT_MAX,
            change: ReportableChange::U8(if attr_id == ATTR_BATTERY_VOLTAGE { 1 /*100 mV*/ } else { 2 /*1 %*/ }),
        });
        api.configure_reporting(short_addr, SENSOR_EP, my_ep, ClusterId::PowerConfig, &records)
            .unwrap_or_else(|e| log::error!("Failed to send Configure Reporting: {}", e));

        // 3. Read the current values (also tells which of the attributes the sensor supports).
        api.read_attributes(short_addr, SENSOR_EP, my_ep, ClusterId::PowerConfig, &[ATTR_BATTERY_VOLTAGE, ATTR_BATTERY_PERCENTAGE])
            .unwrap_or_else(|e| log::error!("Failed to send Read Attributes: {}", e));
    }
}

impl<T: NodeApi> PowerConfigClient for T {}
