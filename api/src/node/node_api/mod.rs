use ezb_node_raw::{
    ezb_bdb_start_top_level_commissioning,
    ezb_nwk_get_current_channel,
    ezb_nwk_get_extended_address,
    ezb_nwk_get_extended_panid,
    ezb_nwk_get_panid,
    ezb_nwk_get_short_address,
};

use super::{
    AddrMode,
    ClusterId,
    EzbError,
    IeeeAddr,
    Node,
    ReportConfig,
    ZigbeeGuard,
};

use crate::BdbMode;

#[cfg(feature = "dt_ias_cie")]
mod dt_ias_cie;
#[cfg(feature = "dt_ias_cie")]
pub use dt_ias_cie::*;

// ⚡️ EXPLORING this way (suggested by Gemini) of how to:
//  - combine traits from *multiple source files*
//  - ..together so that the application does not need to use "prelude", or the
//    extension traits
//
// The aim is they simply enable a feature, and voilá methods are added to the
// 'NodeApi'.

// Help trait collects extensions together.
pub trait NodeApiExt: private::Sealed {}
impl<T: NodeApi> NodeApiExt for T {}

mod private {
    pub trait Sealed {}
    impl<T: super::NodeApi> Sealed for T {}
}

// Plug in actual extensions, one by one.
#[cfg(feature = "dt_ias_cie")]
impl<T: NodeApi> dt_ias_cie::NodeApiIasCie for T {}

//... tbd. more such extensions

/// Provide applications' event handlers access to (parts of) the C level API.
impl<T: Node> NodeApi for T {}

/// Access to methods of the 'esp_zigbee_lib' from a context (application RTOS
/// thread) that requires locking.
///
/// @note Only methods that *APPLY TO ALL NODES* (not those behind feature
/// flags) should be placed     directly within 'NodeApi'. The rest, e.g.
/// 'dt_ias_cie' live in separate source files, but     **will be visible** to
/// the application **as part** of the same 'NodeApi'.
///
/// @note We could provide a '.guarded(|x| { x.aaa(); x.bbb() } )' interface
/// that has the benefit     of allowing multiple calls per one lock. Currently,
/// we don't. Everything is guarded,     but the application developer _does not
/// need_ to know about it.
pub trait NodeApi {
    /**
     * Get the PAN ID of the network.
     */
    fn get_panid(&self) -> u16 {
        let _guard = ZigbeeGuard::acquire();
        unsafe { ezb_nwk_get_panid() }
    }

    /**
     * Get the extended PAN ID of the network.
     */
    fn get_extended_panid(&self) -> IeeeAddr {
        let _guard = ZigbeeGuard::acquire();
        let v = unsafe { ezb_nwk_get_extended_panid() };
        IeeeAddr(v)
    }

    /**
     * Get the extended (IEEE) address of the device.
     */
    fn get_extended_address(&self) -> IeeeAddr {
        let _guard = ZigbeeGuard::acquire();
        let v = unsafe { ezb_nwk_get_extended_address() };
        IeeeAddr(v)
    }

    /**
     * Get the network (short) address of the device.
     */
    fn get_short_address(&self) -> u16 {
        let _guard = ZigbeeGuard::acquire();
        unsafe { ezb_nwk_get_short_address() }
    }

    /**
     * Get the currently used channel.
     */
    fn get_current_channel(&self) -> u8 {
        let _guard = ZigbeeGuard::acquire();
        unsafe { ezb_nwk_get_current_channel() }
    }

    /**
     * Get the "factory new" status.
     *
     * A factory new device:
     *   - is not part of any network
     *   - has no stored keys
     *   - all settings (bindings, intervals) are at their defaults
     */
    #[cfg(false)] // shouldn't need this?
    fn is_factory_new(&self) -> bool {
        let _guard = ZigbeeGuard::acquire();
        unsafe { ezb_bdb_is_factory_new() }
    }

    /**
     * @brief  Start top level commissioning procedure with specified mode
     * mask.
     *
     * @note This function is intended to be a lower level, common tool.
     * Applications should likely use       node type -specific helper
     * methods (and not directly the modes).
     *
     * Note: Some of the modes apply only to certain node types
     * (NETWORK_FORMATION only to Coordinator       role).
     *
     * Note: Modes are bit patterns.
     *
     * @note It's a little bit strange that the C library only lists
     * 'EZB_ERR_NONE' as a return value.       Does it always succeed?
     * Is this a claim that future version might give errors? #feedback
     */
    #[cfg(any(feature = "coordinator", feature = "router"))]
    fn start_top_level_commissioning(&self, mask: BdbMode) -> Result<(), EzbError> {
        let _guard = ZigbeeGuard::acquire();

        EzbError::wrap(unsafe { ezb_bdb_start_top_level_commissioning(mask.into()) })
    }

    /**
     * Read attributes of a remote device's cluster (ZCL "Read Attributes").
     *
     * @param dst_addr   Short (network) address of the remote device.
     * @param dst_ep     Remote endpoint hosting the cluster (server).
     * @param src_ep     Our endpoint.
     * @param attr_ids   Attribute IDs (cluster specific).
     *
     * @note The values arrive later, as a 'ZclEvent::ReadAttrResp'. With a
     * sleepy end device, this      happens when it next polls its
     * parent (seconds or longer).
     */
    fn read_attributes(
        &self,
        dst_addr: u16,
        dst_ep: u8,
        src_ep: u8,
        cluster: ClusterId,
        attr_ids: &[u16],
    ) -> Result<(), EzbError> {
        use ezb_node_raw::{
            ezb_zcl_cmd_ctrl_t,
            ezb_zcl_read_attr_cmd_req,
            ezb_zcl_read_attr_cmd_t,
        };

        let mut ids: Vec<u16> = attr_ids.to_vec(); // C wants '*mut'

        let mut cmd: ezb_zcl_read_attr_cmd_t = crate::utils::c_zeroed();
        cmd.cmd_ctrl = ezb_zcl_cmd_ctrl_t {
            dst_addr: AddrMode::Short(dst_addr).into(),
            dst_ep,
            src_ep,
            cluster_id: cluster as u16,
            ..crate::utils::c_zeroed() /* standard command, direction "to server", default
                                        * response enabled */
        };
        cmd.payload.attr_number = ids.len() as u8;
        cmd.payload.attr_field = ids.as_mut_ptr();

        let _guard = ZigbeeGuard::acquire();

        // STRONG ASSUMPTION: the command is serialized during the call (i.e.
        // 'ids' need not outlive it). #feedback
        EzbError::wrap(unsafe { ezb_zcl_read_attr_cmd_req(&cmd) })
    }

    /**
     * Configure a remote device to report attributes of one of its clusters
     * to us (ZCL "Configure Reporting").
     *
     * The reports are sent to the destinations in the remote device's
     * *binding table*, so normally you'd first call 'bind_to_us' (for
     * the same cluster).
     *
     * @note The result arrives as a 'ZclEvent::ConfigReportResp'; the
     * reports themselves as 'ZclEvent::ReportAttr'.
     */
    fn configure_reporting(
        &self,
        dst_addr: u16,
        dst_ep: u8,
        src_ep: u8,
        cluster: ClusterId,
        records: &[ReportConfig],
    ) -> Result<(), EzbError> {
        use ezb_node_raw::{
            ezb_zcl_cmd_ctrl_t,
            ezb_zcl_config_report_cmd_req,
            ezb_zcl_config_report_cmd_t,
            ezb_zcl_config_report_record_t,
        };

        let mut recs: Vec<ezb_zcl_config_report_record_t> = records
            .into_iter()
            .map(|r| {
                let ReportConfig {
                    attr_id,
                    min_interval,
                    max_interval,
                    change,
                } = r;

                let attr_type = change.attr_type();
                let reportable_change = change.to_c();

                ezb_zcl_config_report_record_t::new_send(
                    *attr_id,
                    attr_type,
                    min_interval.raw(),
                    max_interval.raw(),
                    reportable_change,
                )
            })
            .collect();

        let mut cmd: ezb_zcl_config_report_cmd_t = crate::utils::c_zeroed();
        cmd.cmd_ctrl = ezb_zcl_cmd_ctrl_t {
            dst_addr: AddrMode::Short(dst_addr).into(),
            dst_ep,
            src_ep,
            cluster_id: cluster as u16,
            ..crate::utils::c_zeroed()
        };
        cmd.payload.record_number = recs.len() as u16;
        cmd.payload.record_field = recs.as_mut_ptr();

        let _guard = ZigbeeGuard::acquire();

        // STRONG ASSUMPTION: as in 'read_attributes'. #feedback
        EzbError::wrap(unsafe { ezb_zcl_config_report_cmd_req(&cmd) })
    }

    /**
     * Ask a remote device to bind one of its clusters to our endpoint (ZDO
     * "Bind Request").
     *
     * Binding tells the remote where to send e.g. attribute reports. The
     * binding is stored in the remote's non-volatile memory.
     *
     * @param dst_addr   Short address of the remote device (the one whose
     * binding table is changed). @param src_ieee   IEEE address of the
     * remote device (the source of the binding; i.e. the same device).
     * @param src_ep     Remote endpoint hosting the cluster.
     * @param our_ep     Our endpoint (the destination of the binding).
     *
     * @note The result is only logged (by the Zigbee task), for now.
     */
    fn bind_to_us(
        &self,
        dst_addr: u16,
        src_ieee: IeeeAddr,
        src_ep: u8,
        cluster: ClusterId,
        our_ep: u8,
    ) -> Result<(), EzbError> {
        use ezb_node_raw::{
            ezb_addr_t,
            ezb_zdo_bind_req,
            ezb_zdo_bind_req_t,
            ezb_zdp_bind_req_field_t,
            ezb_zdp_bind_req_result_t,
        };

        // Called in the Zigbee task. Must not block.
        unsafe extern "C" fn on_bind_result(
            result: *const ezb_zdp_bind_req_result_t,
            _user_ctx: *mut core::ffi::c_void,
        ) {
            let Some(r) = (unsafe { result.as_ref() }) else {
                log::error!("Bind result: (null)");
                return;
            };
            match unsafe { r.rsp.as_ref() } {
                Some(rsp) if r.error == 0 && rsp.status == 0 => log::info!("Bind: success"),
                Some(rsp) => log::warn!(
                    "Bind failed: error {}, ZDP status {:#04x}",
                    r.error,
                    rsp.status
                ),
                None => log::warn!("Bind failed: error {} (no response)", r.error),
            }
        }

        let _guard = ZigbeeGuard::acquire();

        let our_ieee = unsafe { ezb_nwk_get_extended_address() };

        let req = ezb_zdo_bind_req_t {
            dst_nwk_addr: dst_addr,
            field: ezb_zdp_bind_req_field_t {
                src_addr: src_ieee.into(),
                src_ep,
                cluster_id: cluster as u16,
                dst_addr_mode: 0x03, // 64-bit extended address (+ endpoint)
                dst_addr: ezb_addr_t {
                    extended_addr: IeeeAddr(our_ieee).into(),
                },
                dst_ep: our_ep,
            },
            cb: Some(on_bind_result),
            user_ctx: core::ptr::null_mut(),
        };

        // STRONG ASSUMPTION: as in 'read_attributes'. #feedback
        EzbError::wrap(unsafe { ezb_zdo_bind_req(&req) })
    }

    /**
     * @brief Perform "factory reset" procedure
     * @note The device will completely erase the `zb_storage` partition and
     * then restart
     */
    #[cfg(false)]
    fn factory_reset(&self) {
        let _guard = ZigbeeGuard::acquire();
        unsafe { esp_zb_factory_reset() }
    }
}
