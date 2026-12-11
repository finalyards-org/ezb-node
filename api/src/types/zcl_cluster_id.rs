use ezb_node_raw::{
    ezb_zcl_cluster_id_e,
    ezb_zcl_cluster_id_t,
};

use super::{
    AttrId,
    ZclAttr,
    ZclValue,
};

// For now, enough to pass the values we actually are using in applications.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::FromRepr, strum::Display)]
#[repr(u16)] // we know this by the C library
pub enum ClusterId {
    Basic = ezb_zcl_cluster_id_e::EZB_ZCL_CLUSTER_ID_BASIC as _,
    PowerConfig = ezb_zcl_cluster_id_e::EZB_ZCL_CLUSTER_ID_POWER_CONFIG as _,
    //...
    Diagnostics = ezb_zcl_cluster_id_e::EZB_ZCL_CLUSTER_ID_DIAGNOSTICS as _,
    //...
    IasZone = ezb_zcl_cluster_id_e::EZB_ZCL_CLUSTER_ID_IAS_ZONE as _,
}

impl ClusterId {
    pub(crate) fn parse(v: ezb_zcl_cluster_id_t /* u16 */) -> Option<Self> {
        // We have two ranges of checks:
        //  - 'esp_zigbee_lib': check against completely unknown values
        //  - us: check against cluster id's 'ezb_node' does not yet support
        //
        ClusterId::from_repr(v).or_else(|| {
            if ezb_zcl_cluster_id_e::parse(v).is_some() {
                log::error!("ZCL cluster ID not supported (please add it): {}", v);
            } else {
                log::error!(
                    "Invalid ZCL cluster ID (not recognized by esp_zigbee_lib): {}",
                    v
                );
            }
            None
        })
    }

    /// Log an attribute value belonging to this cluster.
    ///
    pub fn fmt_attr_value<'a>(&self, attr_value: &'a ZclAttr) -> AttrDisplay<'a> {
        AttrDisplay(*self, attr_value)
    }

    /// Log an attribute id belonging to this cluster.
    ///
    pub fn fmt_attr_id<'a>(&self, attr_id: &'a AttrId) -> AttrIdDisplay<'a> {
        AttrIdDisplay(*self, attr_id)
    }
}

/// Helper to apply 'Display' to cluster attribute values.
///
pub struct AttrDisplay<'a>(ClusterId, &'a ZclAttr);

impl core::fmt::Display for AttrDisplay<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self(cluster_id, value) = *self;

        match cluster_id {
            ClusterId::PowerConfig => power_config::fmt_attr_value(value, f),
            ClusterId::IasZone => ias_zone::fmt_attr_value(value, f),
            //
            ClusterId::Basic => basic::fmt_attr_value(value, f),
            ClusterId::Diagnostics => diagnostics::fmt_attr_value(value, f),
            // exhaustive
        }
    }
}

/// Helper to apply 'Display' to cluster attribute ids.
///
pub struct AttrIdDisplay<'a>(ClusterId, &'a AttrId);

impl core::fmt::Display for AttrIdDisplay<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self(cluster_id, attr_id) = *self;

        let s_opt = match cluster_id {
            ClusterId::PowerConfig => power_config::parse_attr_id(attr_id),
            ClusterId::IasZone => ias_zone::parse_attr_id(attr_id),
            ClusterId::Basic => basic::parse_attr_id(attr_id),
            ClusterId::Diagnostics => diagnostics::parse_attr_id(attr_id),
            //
            // exhaustive
        };

        if let Some(s) = s_opt {
            write!(f, "{}", s)
        } else {
            log::warn!("Unrecognized attr id ({:?}): {:?}", cluster_id, attr_id);
            write!(f, "{:?}: {:?} [unrecognized]", cluster_id, attr_id)
        }
    }
}

mod power_config {
    use super::{AttrId, ZclAttr, ZclValue};

    const MY_NAME: &'static str = "PowerConfig";

    pub(crate) const ATTR_BATTERY_VOLTAGE: AttrId =     AttrId(0x0020); // uint8 [100 mV]
    pub(crate) const ATTR_BATTERY_PERCENTAGE: AttrId =  AttrId(0x0021); // uint8 [0.5 %]

    pub(super) fn fmt_attr_value(attr_value: &ZclAttr, f: &mut core::fmt::Formatter<'_> ) -> core::fmt::Result {
        match (attr_value.id(), attr_value.value()) {
            (ATTR_BATTERY_VOLTAGE, ZclValue::U8(v)) => {
                write!(f, "Battery voltage: {}.{} V", v / 10, v % 10)
            }
            (ATTR_BATTERY_PERCENTAGE, ZclValue::U8(v)) => {
                // avoid FP math in logging
                write!(f, "Battery remaining: {}.{} %", v / 2, (v % 2) * 5)
            }
            (id, value) => {
                log::warn!("Unrecognized attr or value ({MY_NAME}): {:?}: {:?}", id, value);
                write!(f, "{:?}: {:?} [unrecognized]", id, value)
            }
        }
    }

    pub(super) fn parse_attr_id(attr_id: &AttrId) -> Option<&'static str> {
        let s_ok = match *attr_id {
            ATTR_BATTERY_VOLTAGE => "Battery voltage",
            ATTR_BATTERY_PERCENTAGE => "Battery remaining",
            id => {
                log::warn!("Unrecognized attr id ({MY_NAME}): {:?}", id);
                return None;
            }
        };
        Some(s_ok)
    }
}

mod ias_zone {
    use super::{AttrId, ZclAttr /*, ZclValue*/};
    const MY_NAME: &'static str = "IAS Zone";

    //r pub(crate) const ATTR_BATTERY_VOLTAGE: AttrId =     AttrId(0x0020); // uint8 [100 mV]

    pub(super) fn fmt_attr_value(attr_value: &ZclAttr, f: &mut core::fmt::Formatter<'_> ) -> core::fmt::Result {
        match (attr_value.id(), attr_value.value()) {
            //r(ATTR_BATTERY_VOLTAGE, ZclValue::U8(v)) => {
            //r    write!(f, "Battery voltage: {}.{} V", v / 10, v % 10)
            //r}
            (id, value) => {
                log::warn!("Unrecognized attr or value ({MY_NAME}): {:?}: {:?}", id, value);
                write!(f, "{:?}: {:?} [unrecognized]", id, value)
            }
        }
    }

    pub(super) fn parse_attr_id(attr_id: &AttrId) -> Option<&'static str> {
        log::warn!("Unrecognized attr id ({MY_NAME}): {:?}", attr_id);
        None
    }
}

mod basic {
    use super::{AttrId, ZclAttr /*, ZclValue*/};
    const MY_NAME: &'static str = "Basic";

    //r pub(crate) const ATTR_BATTERY_VOLTAGE: AttrId =     AttrId(0x0020); // uint8 [100 mV]

    pub(super) fn fmt_attr_value(attr_value: &ZclAttr, f: &mut core::fmt::Formatter<'_> ) -> core::fmt::Result {
        match (attr_value.id(), attr_value.value()) {
            //r(ATTR_BATTERY_VOLTAGE, ZclValue::U8(v)) => {
            //r    write!(f, "Battery voltage: {}.{} V", v / 10, v % 10)
            //r}
            (id, value) => {
                log::warn!("Unrecognized attr or value ({MY_NAME}): {:?}: {:?}", id, value);
                write!(f, "{:?}: {:?} [unrecognized]", id, value)
            }
        }
    }

    pub(super) fn parse_attr_id(attr_id: &AttrId) -> Option<&'static str> {
        log::warn!("Unrecognized attr id ({MY_NAME}): {:?}", attr_id);
        None
    }
}

mod diagnostics {
    use super::{AttrId, ZclAttr, /*, ZclValue*/};
    const MY_NAME: &'static str = "Basic";

    //r pub(crate) const ATTR_BATTERY_VOLTAGE: AttrId =     AttrId(0x0020); // uint8 [100 mV]

    pub(super) fn fmt_attr_value(attr_value: &ZclAttr, f: &mut core::fmt::Formatter<'_> ) -> core::fmt::Result {
        match (attr_value.id(), attr_value.value()) {
            //r(ATTR_BATTERY_VOLTAGE, ZclValue::U8(v)) => {
            //r    write!(f, "Battery voltage: {}.{} V", v / 10, v % 10)
            //r}
            (id, value) => {
                log::warn!("Unrecognized attr or value ({MY_NAME}): {:?}: {:?}", id, value);
                write!(f, "{:?}: {:?} [unrecognized]", id, value)
            }
        }
    }

    pub(super) fn parse_attr_id(attr_id: &AttrId) -> Option<&'static str> {
        log::warn!("Unrecognized attr id ({MY_NAME}): {:?}", attr_id);
        None
    }
}
