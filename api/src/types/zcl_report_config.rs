// tbd. Is this something that should be (could be?) in the 'raw' level?
use ezb_node_raw::{
    ezb_zcl_attr_type_e,
    ezb_zcl_attr_variable_t,
};

/**
 * One attribute's reporting configuration, sent to a remote device with
 * 'NodeApi::configure_reporting'.
 *
 * The remote device (cluster server) then reports the attribute:
 *   - at least every 'max_interval_secs' (even if it hasn't changed), and
 *   - when it has changed by at least 'change' - but not more often than
 *     every 'min_interval_secs'.
 */
#[derive(Debug, Clone)]
pub struct ReportConfig {
    pub attr_id: u16, // 'AttrId(u16)' if stays in "api"
    pub min_interval: ReportMinInterval,
    pub max_interval: ReportMaxInterval,
    /// Minimum change that triggers a report. The variant also gives the
    /// attribute's type (which must match the attribute's definition in the
    /// cluster).
    pub change: ReportableChange,
}

/// Carrier of '.min_interval' for Report configuration.
///
/// @spec Zigbee Document 075123:
///     - 2.5.10.1 "Read Reporting Configuration Response Command Frame Format"
///         - 2.5.10.1.5 "Minimum Reporting Interval Field"
///
// Carried value:
//     - 0: "immediate reporting" (C API docs)              | no special mention (specs)
//     - 1..=0xfffe: "interval in seconds" (C API docs)     | (same) (specs)
//     - 0xffff: (not mentioned in C API docs)              | "has not been configured" (specs)
#[derive(Debug, Clone, Copy)]
pub struct ReportMinInterval(u16);

impl ReportMinInterval {
    pub const IMMEDIATE: Self = Self(0);    // given special notion in C docs, but really just "0 secs"
    //pub const NOT_CONFIGURED: Self = Self(0xffff);  // from the specs; likely not applicable for 'SEND'

    pub const fn parse_secs(secs: u16) -> Option<Self> {
        match secs {
            0 => Some(Self::IMMEDIATE),     // treat it as if seconds (spec makes no distinction)
            0xffff => None, // invalid, if given as seconds
            x => Some(Self(x)),
        }
    }

    pub(crate) fn raw(&self) -> u16 {
        self.0
    }
}

/// Carrier of '.max_interval' for Report configuration.
///
/// @spec Zigbee Document 075123:
///     - 2.5.10.1 "Read Reporting Configuration Response Command Frame Format"
///         - 2.5.10.1.6 "Maximum Reporting Interval Field"
///
// Carried value:
//      - 0: (not mentioned in C API docs)              | no special mention (specs)
//      - 1..=0xfffe: "interval in seconds" (API docs)  | (same) (specs)
//      - 0xffff: "disable periodic reporting" (API docs) | "has not been configured" (specs)
#[derive(Debug, Clone, Copy)]
pub struct ReportMaxInterval(u16);

impl ReportMaxInterval {
    pub const DISABLED: Self = Self(0xffff);

    pub const fn parse_secs(secs: u16) -> Option<Self> {
        match secs {
            0 | 0xffff => None, // invalid (as secs)
            x => Some(Self(x)),
        }
    }

    pub(crate) fn raw(&self) -> u16 {
        self.0
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ReportableChange {
    U8(u8),
    U16(u16),
}

impl ReportableChange {
    pub(crate) fn attr_type(&self) -> u8 {
        (match self {
            Self::U8(_) => ezb_zcl_attr_type_e::EZB_ZCL_ATTR_TYPE_UINT8,
            Self::U16(_) => ezb_zcl_attr_type_e::EZB_ZCL_ATTR_TYPE_UINT16,
        }) as u8
    }

    pub(crate) fn to_c(&self) -> ezb_zcl_attr_variable_t {
        let mut v: ezb_zcl_attr_variable_t = crate::utils::c_zeroed();
        match *self {
            Self::U8(x) => v.u8_ = x,
            Self::U16(x) => v.u16_ = x,
        }
        v
    }
}
