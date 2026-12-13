#![cfg(feature = "coordinator")]

use embassy_time::Duration;

use crate::{
    AppSignal,
    AuthStatus,
    BdbMode,
    BdbStatus,
    IeeeAddr,
    Node,
    NodeApi,
    ZclEvent,
};

#[cfg(false)]   // for the parked 'CommissionerInternal'
use {
    ezb_node_raw::ezb_bdb_open_network,
    crate::{EzbError, ZigbeeGuard},
};

/// Application can 'implement Commissioner' instead of 'Node', and it will get
/// commissioning protocol handled.
pub trait Commissioner {
    /// A way for the application to follow what's happening (optional).
    /* (only if needed) async */
    fn on_commissioning(&mut self, ev: CommissioningEvent) {
        let _ = ev;
        /* nada */
    }

    // Pass-through from 'Node'
    fn on_zcl_event(&mut self, zcl_event: ZclEvent);
}

impl<T: Commissioner> Node for T {
    async fn on_app_signal(&mut self, signal: AppSignal) {
        handle_app_signal(self, signal).await;
    }

    fn on_zcl_event(&mut self, ev: ZclEvent) {
        Commissioner::on_zcl_event(self, ev);
    }
}

// Parked: network steering already opens the network (see 'BdbSignalSteering' below). Bring back (or make public)
// when an application needs to re-open the network later.
//
// Implement whenever 'Commissioner' is implemented - hidden from out-of-crate (application).
#[cfg(false)]
impl<T: Commissioner> CommissionerInternal for T {}

/// Implementation details
#[cfg(false)]
trait CommissionerInternal: Commissioner + NodeApi {
    /**
     * Open the network for joining.
     *
     * @param dur_secs After this time, the permit expires. Range is 1..254 seconds.
     *      Typical use in examples involving manual feeding of install codes is 180s.
     *
     * @note Since the call is synchronous (it only starts the join), error situations are not
     *      well understood: the C side can err on "not memory" (panic might be justified) and
     *      "on failed" (what is that, really??) - which is vague (again, panic).
     */
    fn open_network(&self, dur_secs: JoinWindowSecs) -> () {
        let _guard = ZigbeeGuard::acquire();
        EzbError::wrap(unsafe {
            ezb_bdb_open_network(dur_secs.0)
            // docs don't care to mention the unit (2.1.0), but examples use seconds.
        })
        .unwrap_or_else(|e| {
            panic!("'ezb_bdb_open_network' failed with: {}", e);
        });
    }
}

/**
 * Handle the Zigbee device commissioning.
 *
 * Called by: 'Node::run_loop'
 *
 * @note Having this 'async' helps with handling timings (state lives within
 * the async block).
 */
pub(crate) async fn handle_app_signal<C: Commissioner>(this: &mut C, sig: AppSignal) {
    use AppSignal::*;

    const _1S: Duration = Duration::from_secs(1);

    let enter_commission_mode = |mode: BdbMode| {
        this.start_top_level_commissioning(mode)
            .expect("Unable to commit the top level commissioning state"); // tbd. does this occur?
    };

    let enter_commission_mode_after = async |dur: Duration, mode: BdbMode| {
        embassy_time::Timer::after(dur).await;
        enter_commission_mode(mode)
    };

    // Note: Let's make 'on_commissioning' 'async' _only_ if there is application level need.
    //
    // Note: If there is an error, all we really can is log it, and keep going.

    match sig {
        ZdoSignalSkipStartup => {
            log::info!("Initialize Zigbee stack");
            enter_commission_mode(BdbMode::Initialization)
        }

        // tbd. Differentiate with the kind of message, instead of '.is_factory_new()'.
        //
        /***r
        BdbSignalDeviceFirstStart(BdbStatus::Success) | BdbSignalDeviceReboot(BdbStatus::Success) => {
            let is_new = self.is_factory_new();
            log::info!("Device started up in {} mode.", if is_new {"factory-reset"} else {"commissioned"});
            if is_new {
                enter_commission_mode(BdbMode::NetworkFormation)
            } else {
                // Open for pairing for a moment, to collect devices that used to be in the network.
                //  ^-- @claude: Is that a correct description?
                //
                self.start_top_level_commissioning(BdbMode::NetworkSteering)
                    .unwrap_or_else(|e| log::warn!("Failed to start commissioning after reboot: {}", e));
            }
        },***/
        BdbSignalDeviceFirstStart(BdbStatus::Success) => {
            log::info!("Device started up: factory-reset");
            enter_commission_mode(BdbMode::NetworkFormation)
        }
        BdbSignalDeviceReboot(BdbStatus::Success) => {
            log::info!("Device started up: already commissioned");

            // Network steering opens the network for *new* devices to join. Devices that were
            // already in the network don't need this: they keep their keys and simply continue.
            //
            this.start_top_level_commissioning(BdbMode::NetworkSteering)
                .unwrap_or_else(|e| {
                    log::warn!("Failed to start commissioning after reboot: {}", e)
                });
        }
        BdbSignalDeviceFirstStart(st) | BdbSignalDeviceReboot(st) => {
            log::warn!("{} failed with status = {}; retrying...", sig, st);

            enter_commission_mode_after(_1S, BdbMode::Initialization).await;
        }

        BdbSignalFormation(BdbStatus::Success) => {
            log::info!(
                "Formed network successfully: Extended PAN ID: {}, PAN ID: {}, Channel:{}, Short \
                 Address: {:#06x}",
                this.get_extended_panid(),
                this.get_panid(),
                this.get_current_channel(),
                this.get_short_address()
            );
            enter_commission_mode(BdbMode::NetworkSteering)
        }
        BdbSignalFormation(st) => {
            log::warn!("Failed to form network: {}, st = {}", sig, st);

            enter_commission_mode_after(_1S, BdbMode::NetworkFormation).await;
        }

        BdbSignalSteering(BdbStatus::Success) => {
            log::info!("Network steering completed.");

            // Network steering itself opens the network (BDB: Mgmt_Permit_Joining_req, 180 s); no need to call
            // 'open_network'. This shows as 'NwkSignalPermitJoinStatus' (logged as "Network ... is open for 180
            // seconds"), arriving even before this signal. Verified from device logs (Dec 2026).
        }
        BdbSignalSteering(st) => {
            log::warn!("Failed the network steering: st = {}", st);

            enter_commission_mode_after(_1S, BdbMode::NetworkSteering).await;
        }

        // tbd. how do we provide information to the app about this?
        ZdoSignalDeviceAnnce {
            short_addr,
            device_addr,
            ..
        } => {
            log::info!(
                "New device commissioned or rejoined: {:#06x} ({})",
                short_addr,
                device_addr
            );
        }

        // Authorization = the joining device has completed the Trust Center Link Key exchange (Zigbee 3.0).
        //
        // This can be a trigger for the application level to do some initialization on the remote device,
        // e.g. providing _out_ address to an IAS CIE device. See 'demo/2'.
        //
        // Note: A rejoining (already authorized) device may not cause this signal. That's fine: it keeps
        //      the CIE address and enrollment from the earlier join.
        //
        ZdoSignalDeviceAuthorized {
            short_addr,
            device_addr,
            status: AuthStatus::Success,
            ..
        } => {
            log::info!("Device authorized: {:#06x} ({})", short_addr, device_addr);

            this.on_commissioning(CommissioningEvent::DeviceAuthorized {
                short_addr,
                device_addr,
            });
        }
        ZdoSignalDeviceAuthorized {
            short_addr,
            device_addr,
            status,
            ..
        } => {
            // 'Timeout' / 'Failed'. The device will leave the network.
            log::warn!(
                "Device {:#06x} ({}) failed authorization: {}",
                short_addr,
                device_addr,
                status
            );

            this.on_commissioning(CommissioningEvent::DeviceAuthorizationFailed {
                short_addr,
                device_addr,
                auth_status: status,
            });
        }

        NwkSignalPermitJoinStatus { is_opened_for } => {
            let pan_id = this.get_panid();
            match is_opened_for {
                Some(dur) => log::info!("Network {} is open for {} seconds", pan_id, dur.as_secs()),
                None => log::info!("Network {} closed, devices joining not allowed.", pan_id),
            };
        }

        ZdoSignalLeaveIndication { short_addr, .. } => {
            log::info!("Node {:#06x} is leaving the network.", short_addr);
        }

        _ => {
            log::info!("Zigbee APP signal: {sig}");
        }
    }
}

/// Application level events about commissioning.
///
/// Can be used e.g. to show UI changes (e.g. change the color of a LED).
#[derive(Debug, Clone)]
pub enum CommissioningEvent {
    DeviceAuthorized {
        short_addr: u16,
        device_addr: IeeeAddr,
    },
    DeviceAuthorizationFailed {
        short_addr: u16,
        device_addr: IeeeAddr,
        auth_status: AuthStatus,
    },
    // tbd. Add events, as there is application demand.
    //...
}

/// Zigbee 3.0 network permit joining duration (0x00..=0xFE seconds).
///
/// Value `0xFF` (forever) is forbidden in Zigbee R21 / 3.0 specifications.
#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
pub struct JoinWindowSecs(u8);

impl JoinWindowSecs {
    /// Close the network immediately (`0x00`).
    pub const CLOSED: Self = Self(0x00);

    /// Default Zigbee BDB minimum commissioning window (`180` seconds).
    pub const BDB_DEFAULT: Self = Self(180);

    /// Maximum allowed single window in Zigbee 3.0 (`254` / `0xFE` seconds).
    pub const MAX: Self = Self(0xFE);

    /// Creates a new `JoinWindowSecs` from seconds (`0..=254`).
    ///
    /// # Panics
    /// Panics if `secs == 0xFF` (255). When evaluated in a `const` context, this triggers a
    /// compile-time error.
    pub const fn from_secs(secs: u8) -> Self {
        assert!(secs != 0xFF,
            "'JoinWindowSecs' cannot be 0xFF (forbidden in Zigbee 3.0); max is 0xFE (254s)"
        );
        Self(secs)
    }
}
