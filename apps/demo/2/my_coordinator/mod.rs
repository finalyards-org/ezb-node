use ezb_node::{
    //ClusterId,
    Commissioner,
    CommissioningEvent,
    IeeeAddr,
    Node,
    NodeApi,
    NodeApiIasCie,
    ZclAttrReadResp,
    ZclEvent,
    //ZclAttr,
    //ZclValue,
    config::DeviceType,
};

#[path = "../.conf.rs"]
mod cfg;

/// Get the endpoint assigned to IAS CIE in the TOML.
//
// Note: It's possible to make this 'const' (needs changes in 'config'). #later
//
fn my_ias_cie_ep() -> u8 {
    cfg::get().my_ep_for(DeviceType::IasCie)
        .expect("No 'IasCie' endpoint in the TOML")
}

mod ias_zone_client;
use ias_zone_client::IasZoneClient;

mod power_config_client;
use power_config_client::PowerConfigClient;

pub struct MyCoordinator {
    /// None: no sensor known, yet
    /// Some: How to reach the sensor.
    sensor: Option<(u16, IeeeAddr)>
}

impl MyCoordinator {
    pub fn new() -> Result<Self, ezb_node::Error> {
        let () = <Self as Node>::init(cfg::get())?;
        Ok(Self {
            sensor: None
        })
    }
}

/// Let the library handle commissioning (implement 'Commissioner' instead of 'Node').
///
impl Commissioner for MyCoordinator {

    fn on_commissioning(&mut self, ev: CommissioningEvent) {
        use wiser_sensor::WISER_SENSOR_EP as SENSOR_EP;

        #[allow(non_camel_case_types)]
        type e = CommissioningEvent;

        match ev {
            // Talk to the device (ZCL) only after this! Starting the IAS CIE address write already
            // at Device Announce led - repeatedly - to the key exchange timing out (status 1)
            // and the sensor leaving the network.
            //
            // A sleepy end device only polls its parent now and then, so our ZCL traffic likely
            // competed with the key exchange. (speculation)
            //
            e::DeviceAuthorized { short_addr, device_addr } => {

                self.sensor = Some((short_addr, device_addr));

                // Tell the sensor who its CIE is. Many zone devices send "Zone Enroll Request"
                // only after this.
                //
                // Note: Done for any authorized device; the only one we expect is the door/window sensor.
                //
                log::info!("Writing our IEEE address ({}) as IAS CIE address to {:#06x}, ep {}",
                    self.get_extended_address(), short_addr, SENSOR_EP);

                self.write_ias_cie_address(short_addr, SENSOR_EP, my_ias_cie_ep())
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

    /**
    * Run the received ZCL event through our logic.
    */
    fn on_zcl_event(&mut self, ev: &ZclEvent) {
        use ZclEvent::*;

        // Give the IAS CIE and PowerConfig handlers a first pick on the events.
        //
        if IasZoneClient::handle_zcl_event(self, ev) .is_break() {
            return;
        }
        if PowerConfigClient::handle_zcl_event(self, ev) .is_break() {
            return;
        }

        match ev {
            WriteAttrResp { .. } => {
                // Expected as a response to 'write_ias_cie_address'.
                log::info!("Write Attributes response: {:?}", ev);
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
                        ZclAttrReadResp::Success(value) =>
                            log::info!( "{}", info.cluster_id.fmt_attr_value(value) ),
                        ZclAttrReadResp::Failure(id, err) =>
                            log::warn!("Read Attributes ({}): failed: {}", info.cluster_id.fmt_attr(id), err),
                    }
                }
            },

            ReportAttr { ref info, ref variables, .. } => {
                // E.g. Power Configuration (0x0001) battery attributes (see 'setup_battery_reporting').
                log::info!("Attribute report ({}):", info.cluster_id);
                for value in variables {
                    log::info!( "{}", info.cluster_id.fmt_attr_value(value) );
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

mod wiser_sensor {
    /// Endpoint of the door/window sensor's IAS Zone (server) cluster.
    ///
    /// Endpoint 1 is the most common for single-function sensors.
    /// Verified for: Wiser CCT591011
    pub(crate) const WISER_SENSOR_EP: u8 = 1;
}
