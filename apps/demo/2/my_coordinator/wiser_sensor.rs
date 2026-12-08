/// Information about the Wise window/door sensor CCT591011
struct WiserSensor;

impl WiserSensor {
    /// Endpoint of the door/window sensor's IAS Zone (server) cluster.
    ///
    /// Endpoint 1 is the most common for single-function sensors.
    /// Verified for: Wiser CCT591011
    pub const SENSOR_EP: u8 = 1;

    //...
}
