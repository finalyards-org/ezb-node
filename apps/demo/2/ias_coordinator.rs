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
    //r NodeApiIasCie,
    ReportConfig,
    ReportableChange,
    ZclAttr,
    ZclAttrReadResp,
    ZclEvent,
    ZclValue,
};
use ezb_node::config::DeviceType;

use embassy_time::Duration;

#[path = "../.conf.rs"]
mod cfg;

mod ias_zone_client;

mod wiser_sensor;
use wiser_sensor::WiserSensor;

pub struct MyCoordinator {
    /// The (latest) authorized sensor.
    /// The Enroll Request only carries the short address, but binding needs the IEEE one, too.
    sensor: Option<(u16, IeeeAddr)>,

    //r power_config_client: PowerConfigClient,
}

impl MyCoordinator {
    pub fn new() -> Result<Self, ezb_node::Error> {
        let () = <Self as Node>::init(cfg::get())?;
        Ok(Self {
            sensor: None
        })
    }

    /// Get the endpoint assigned to IAS CIE in the TOML.
    fn my_ias_cie_ep() -> u8 {
        cfg::get().my_ep_for(DeviceType::IasCie)
            .expect("No 'IasCie' endpoint in the TOML")
    }

    /// Log an attribute value; Power Configuration battery attributes in human units.
    #[cfg(false)] //r
    fn log_attr(cluster_id: ClusterId, attr: &ZclAttr) {
        match (cluster_id, attr.id().0, attr.value()) {
            (ClusterId::PowerConfig, ATTR_BATTERY_VOLTAGE, ZclValue::U8(v)) =>
                log::info!("Battery voltage: {}.{} V", v / 10, v % 10),
            (ClusterId::PowerConfig, ATTR_BATTERY_PERCENTAGE, ZclValue::U8(v)) =>
                log::info!("Battery remaining: {} %", *v as f32 / 2.0),
            _ =>
                log::info!("Attribute ({}): {:?}", cluster_id, attr),
        }
    }
}

/// Get notified of changes in the network.
///
impl Commissioner for MyCoordinator {

    fn on_commissioning_event(&mut self, ev: CommissionerEvent) {
        use CommissionerEvent::*;

        match ev {
            // Talk to the device (ZCL) only after this! Starting the IAS CIE address write already
            // at Device Announce (code was different, back then..) led - repeatedly - to the
            // key exchange timing out (status 1) and the sensor leaving the network.
            //
            // A sleepy end device only polls its parent now and then, so our ZCL traffic likely
            // competed with the key exchange. (speculation)
            //
            DeviceAuthorized { device_addr, status } => {
                const SENSOR_EP = WiserSensor::SENSOR_EP;

                self.sensor = Some((short_addr, device_addr));

                // Tell the sensor who its CIE is. Many zone devices send "Zone Enroll Request"
                // only after this.
                //
                // Note: Done for any authorized device; the only one we expect is the door/window sensor.
                //
                log::info!("Writing our IEEE address ({}) as IAS CIE address to {:#06x}, ep {}",
                    self.get_extended_address(), short_addr, SENSOR_EP);

                self.write_ias_cie_address(short_addr, SENSOR_EP, Self::my_ias_cie_ep())
                    .unwrap_or_else(|e| log::error!("Failed to write IAS CIE address: {}", e));

                // Battery reporting. Only after a (fresh) join, since we need the sensor's IEEE address from
                // the authorization. A sensor that re-enrolls without a re-join keeps its earlier configuration.
                //
                // @claude: This is a different place than before (where the call was made as part of
                //      'IasZoneEnrollReq' handling. This should be fine? Separates battery and IAS CIE.
                //
                self.setup_battery_reporting(short_addr, device_addr);
            },

            _ => {
                log::debug!("Commissioning heads up: {:?}", ev);
            }
        }
    }
}

impl Node for MyCoordinator {

    /**
    * Run the received ZCL event through our logic.
    */
    fn on_zcl_event(&mut self, ev: ZclEvent) {
        use ZclEvent::*;

        // Give the IAS CIE and PowerConfig handlers a first pick on the events.
        //
        if self.ias_client.handle_zcl_event(ev) {
            return;
        }

        // Obs.!
        //      We might want to know more about failed events. If so, the C side has 'CommonInfo'.
        //      We can pass an 'Either' here (instead of 'Result', that gives wrong vibes).
        //
        match ev {
            //r SetAttrValue { .. } => {
            //r     // Not expected: we don't have application attributes. tbd. remove, once confirmed in practice.
            //r     log::warn!("Unexpected: {:?}", ev);
            //r },

            WriteAttrResp { .. } => {
                // Expected as a response to 'write_ias_cie_address'.
                log::info!("Write Attributes response: {:?}", ev);
            },

            // tbd. move to -> ias_zone_client.
            #[cfg(false)]
            IasZoneEnrollReq { ref header, zone_type, manuf_code, .. } => {
                log::info!("Zone Enroll Request: zone type {:#06x}, manufacturer {:#06x}; accepting as zone {}",
                    zone_type, manuf_code, ZONE_ID);

                self.ias_zone_enroll_response(header, ZONE_ID, IasZoneEnrollResponse::Success)
                    .unwrap_or_else(|e| log::error!("Failed to send Zone Enroll Response: {}", e));

                // Battery reporting. Only after a (fresh) join, since we need the sensor's IEEE address from
                // the authorization. A sensor that re-enrolls without a re-join keeps its earlier configuration.
                match self.sensor {
                    Some((short_addr, ieee)) => self.setup_battery_reporting(short_addr, ieee),
                    None => log::warn!("Sensor's IEEE address unknown; not setting up battery reporting.")
                }
            },

            ConfigReportResp { ref info, ref failures, .. } => {
                if failures.is_empty() {
                    log::info!("Configure Reporting ({}): success", info.cluster_id);
                } else {
                    log::warn!("Configure Reporting ({}): failed for {:?}", info.cluster_id, failures);
                }
            },

            ReadAttrResp { ref info, ref variables, .. } => {
                for v in variables {
                    match v {
                        ZclAttrReadResp::Success(attr) => Self::log_attr(info.cluster_id, attr),
                        ZclAttrReadResp::Failure(id, err) =>
                            log::warn!("Read Attributes ({}): attribute {:#06x} failed: {}", info.cluster_id, id.0, err),
                    }
                }
            },

            #[cfg(false)]   //r: in 'ias_zone_client'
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
            },

            ReportAttr { ref info, ref variables, .. } => {
                // E.g. Power Configuration (0x0001) battery attributes (see 'setup_battery_reporting').
                log::info!("Attribute report ({}):", info.cluster_id);
                for attr in variables {
                    Self::log_attr(info.cluster_id, attr);
                }
            },

            DefaultResp { err, .. } => {
                //ezb_zcl_cmd_default_rsp_message_t *default_rsp = (ezb_zcl_cmd_default_rsp_message_t *)message;
                log::info!("Received ZCL Default Response, status: {}",
                    match err {
                        Some(e) => e.to_string(),
                        None => "success".into(),
                    }
                );
            },
            _ => {
                log::warn!("ZCL Core Action (not handled): {:?}", ev);
            }
        }
    }
}
