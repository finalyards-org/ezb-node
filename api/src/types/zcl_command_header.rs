use ezb_node_raw::{
    ezb_zcl_cluster_cmd_ctrl_s,
    ezb_zcl_cmd_hdr_s,
};

use super::AddrMode;
use crate::ClusterId;

/**
 * @brief Structure containing information about a received ZCL command.
 *
 * Populated when a ZCL command is received and contains all addressing and
 * frame control information from the command header.
 */
//typedef struct ezb_zcl_cmd_hdr_s {
//     ezb_address_t src_addr;   /*!< Source address (short and IEEE address). */
//     ezb_address_t dst_addr;   /*!< Destination address of the command. */
//     uint8_t       src_ep;     /*!< Source endpoint ID. */
//     uint8_t       dst_ep;     /*!< Destination endpoint ID. */
//     uint16_t      cluster_id; /*!< Cluster ID for the command. */
//     uint16_t      profile_id; /*!< Application profile identifier (e.g., 0x0104 for Home
// Automation). */     uint8_t       fc;         /*!< Frame control byte (frame type, direction,
// etc.). */     uint16_t      manuf_code; /*!< Manufacturer code (0x0000 if not
// manufacturer-specific). */     uint8_t       tsn;        /*!< Transaction sequence number
// (0x00-0xFF). */     int8_t        rssi;       /*!< Received signal strength indicator in dBm. */
//     uint8_t       cmd_id;     /*!< Command identifier (0x00-0xFF). */
// } ezb_zcl_cmd_hdr_t;
//
// typedef struct ezb_address_s {
//     ezb_addr_mode_t addr_mode;  /*!< Address mode, refer to @ref ezb_addr_mode_e */
//     ezb_addr_t u;               /*!< The data of address, refer to @ref ezb_addr_u */
// } ezb_address_t;
//
//typedef union ezb_addr_u {
//     ezb_shortaddr_t short_addr;   /*!< 16-bit network short address */
//     ezb_grpaddr_t group_addr;     /*!< Group address information */
//     ezb_extaddr_t extended_addr;  /*!< 64-bit extended address */
// } ezb_addr_t;
#[derive(Debug, Clone)]
#[non_exhaustive]   // C side has added fields in the past; this ensures applications need to use '..' and their code won't break.
                    //      - esp_zigbee_lib 2.1.1: 'lqi' field was added
pub struct CommandHeader {
    pub src_addr: AddrMode,
    pub dst_addr: AddrMode,
    pub src_ep: u8,
    pub dst_ep: u8,
    pub cluster_id: ClusterId,
    #[allow(non_snake_case, dead_code)]
    profile_id_X: u16, // tbd. enum?
    #[allow(non_snake_case, dead_code)]
    fc_X: u8, // tbd. enum?
    /// Manufacturer code
    pub manuf_code: Option<ManufacturerCode>,
    /// Transaction sequence number (0x00..= 0xff).
    pub tsn: u8,
    /// Received signal strength indicator in dBm.
    pub rssi: i8,
    /// Command identifier (0x00-0xFF). Each cluster has their own
    /// interpretations.
    pub cmd_id: u8,
    /// Link quality indicator (since 'esp_zigbee_lib' 2.1.1)
    pub lqi: u8,  // 0..= 255 (worst..best); from Zigbee specs
}

impl CommandHeader {
    /**
     * Prepare a command header from C struct.
     */
    pub(crate) fn parse(v: *const ezb_zcl_cmd_hdr_s) -> Option<Self> {
        let v = unsafe { v.as_ref() }?; // fail parsing if 'null'

        let ezb_zcl_cmd_hdr_s {
            src_addr,
            dst_addr,
            src_ep,
            dst_ep,
            cluster_id,
            profile_id,
            fc,
            manuf_code,
            tsn,
            rssi,
            cmd_id,
            lqi,
        } = *v;
        // if new fields are added, won't compile!

        let mc_opt = ManufacturerCode::parse(manuf_code);

        let o = Self {
            src_addr: AddrMode::parse(src_addr)?,
            dst_addr: AddrMode::parse(dst_addr)?,
            src_ep,
            dst_ep,
            cluster_id: ClusterId::parse(cluster_id)?,
            profile_id_X: profile_id,
            fc_X: fc,
            manuf_code: mc_opt,
            tsn,
            rssi,
            cmd_id,
            lqi,
        };
        Some(o)
    }

    /**
     * Command control for *replying* to the sender of this command: their
     * address and endpoint become the destination; the endpoint the
     * command came to becomes the source.
     */
    #[allow(dead_code)] // not used in all feature combinations
    pub(crate) fn reply_ctrl(&self) -> ezb_zcl_cluster_cmd_ctrl_s {
        ezb_zcl_cluster_cmd_ctrl_s {
            dst_addr: self.src_addr.clone().into(),
            dst_ep: self.src_ep,
            src_ep: self.dst_ep,
            ..crate::utils::c_zeroed() // 'dis_default_rsp: false', no confirmation context
        }
    }
}

// Since we test against certain devices, we may just as well provide manufacturer codes.
#[derive(Debug, Copy, Clone)]
pub enum ManufacturerCode {
    SchneiderElectric,
    _Other(u16)
}

impl ManufacturerCode {
    fn parse(v: u16) -> Option<Self> {
        let known = match v {
            0x105e => Self::SchneiderElectric,
            _ => return None
        };
        Some(known)
    }
}
