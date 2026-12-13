# Demo 2 - Manual testing

Manual test cases for the IAS CIE coordinator (devkit) + Wiser CCT591011 door/window sensor. 

>These are very terse, mainly a checklist for the author.

- Run the commands in the `apps` folder. 
- Compare the logs with the **expected lines** below.


## Operating the sensor

>Hint: Use the smaller piece (a corner) to press the RESET/SETUP button.

<p />

>Advice: To remove the battery, use a **plastic** spatula (or, you can use a corner of the battery cover, itself!).

**triple press**

- LED blinks orange 🟧 🟧 🟧 ~30 s

	The sensor tries to join using its **current network information**. 
	Enough when it has dropped from the *same* network.

**triple press + long press** (~10 s)

- LED flashes red 🟥 🟥 🟥

	**FACTORY RESET**: the sensor forgets its network.
	Needed for "first time" testing.


## Editing the source code

### Frequent battery status reports

To not need to wait 12 hours, or until the battery changes its state, edit these two lines in ``power_config_client.rs``:

```
const BATTERY_REPORT_MIN: ReportingMinInterval = ReportingMinInterval::parse_secs(10).unwrap();
const BATTERY_REPORT_MAX: ReportingMaxInterval = ReportingMaxInterval::parse_secs(30).unwrap();
```

The `Max` value is the defining one. You will now get battery reports without waiting a full day. ☀️

>🔅 The setting is **stored in the sensor** when it **joins the network**. To apply a new limit, you must not only `j dr` but **also factory reset** the sensor.


## T1.1 - Fresh start: sensor joins and enrolls

**Preconditions:**

- devkit erased (`espflash erase-flash`)
- sensor factory reset (see above)
- the sensor's install code is in `demo/2/app.toml`

**Steps:**

1. `just dr`
2. Wait for "Network ... is open for 180 seconds". 
3. Triple press the sensor's button. => 🟧 🟧 🟧

**Expected, log output:**

```
I (...) ezb_node::extras::commissioner: Network 58473 is open for 180 seconds
D (22308) ezb_node::node::zigbee_task: Received: ZdoSignalDeviceUpdate { device_addr: IeeeAddr(4625295773332831549), short_addr: 41592, status_X: 1, tc_action_X: 0, parent_short: 0 }
I (22324) ezb_node::extras::commissioner: Zigbee APP signal: ZdoSignalDeviceUpdate { device_addr: IeeeAddr(4625295773332831549), short_addr: 41592, status_X: 1, tc_action_X: 0, parent_short: 0 }
D (22556) ezb_node::node::zigbee_task: Received: ZdoSignalDeviceAnnce { short_addr: 41592, device_addr: IeeeAddr(4625295773332831549), capability_X: 128 }
I (22570) ezb_node::extras::commissioner: New device commissioned or rejoined: 0xa278 (40:30:59:ff:fe:9e:7d:3d)
D (26083) ezb_node::node::zigbee_task: Received: ZdoSignalDeviceAuthorized { device_addr: IeeeAddr(4625295773332831549), short_addr: 41592, auth_type: Tclk, status: Success }
I (26089) ezb_node::extras::commissioner: Device authorized: 0xa278 (40:30:59:ff:fe:9e:7d:3d)
I (26096) 2_door::my_coordinator: Writing our IEEE address (fc:01:2c:ff:fe:f9:04:38) as IAS CIE address to 0xa278, ep 1
I (26646) 2_door::my_coordinator: Write Attributes response: WriteAttrResp { info: CommonInfo { err: None, dst_ep: 1, cluster_id: IasZone, cluster_role: Client }, header: CommandHeader { src_addr: Short(41592), dst_addr: Short(0), src_ep: 1, dst_ep: 1, cluster_id: IasZone, profile_id_X: 260, fc_X: 8, manuf_code: None, tsn: 0, rssi: -78, cmd_id: 4, lqi: 10 }, variables: [Success] }
I (26669) ezb_node::node::node_api: Bind: success
I (26706) 2_door::my_coordinator: Attribute report (PowerConfig):
I (26706) 2_door::my_coordinator: Battery remaining: 87.0 %
I (26706) 2_door::my_coordinator: Attribute report (PowerConfig):
I (26712) 2_door::my_coordinator: AttrId(256): U8(0) [unrecognized]
I (26718) 2_door::my_coordinator: Configure Reporting (PowerConfig): success
I (26725) 2_door::my_coordinator: Battery remaining: 87.0 %
I (26730) 2_door::my_coordinator: Battery voltage: 2.8 V
I (26900) 2_door::my_coordinator: Attribute report (IasZone):
I (26900) 2_door::my_coordinator: AttrId(2): Map16(49) [unrecognized]
I (27583) 2_door::my_coordinator::ias_zone_client: Zone Enroll Request: zone type 0x0015, manufacturer 0x105e; accepting as zone 0
I (28124) 2_door::my_coordinator::ias_zone_client: Zone 0: OPEN (zone status 0x0031)
I (28125) 2_door::my_coordinator: Received ZCL Default Response, status: success
```

**Expected, sensor**

Sensor's LED indicator:

- Changes to green 🟩 for 1..3 seconds, then turns off.


**CURRENT STATE:**

| ||
|---|---|
|✅|13-Dec-26|

<!-- ✅ 💔 🫥 -->


## T1.2.a - Battery reports (initial)

Within `T1.1` output, there are:

```
I (26718) 2_door::my_coordinator: Configure Reporting (PowerConfig): success
I (26725) 2_door::my_coordinator: Battery remaining: 87.0 %
I (26730) 2_door::my_coordinator: Battery voltage: 2.8 V
```

**CURRENT STATE:**

| |
|---|
|✅| <!-- ✅ 💔 🫥 -->

## T1.2.b - Battery reports (scheduled)

**Steps**

- Wait for 1min

**Expected log:**

After the initial reports, every N secs, you'd see:	

```
I (84026) 2_door::my_coordinator: Attribute report (PowerConfig):
I (84026) 2_door::my_coordinator: Battery remaining: 88.0 %
I (84037) 2_door::my_coordinator: Attribute report (PowerConfig):
I (84038) 2_door::my_coordinator: Battery voltage: 2.8 V
```

**CURRENT STATE:**

| ||
|---|---|
|✅|13-Dec-26|

<!-- ✅ 💔 🫥 -->


## T1.3 - Open / close

**Preconditions:** 

- Follow from T1.1 (if successful)

**Steps:** 

1. Separate the magnet from the sensor; bring it back. Repeat.

**Expected:**

```
Zone 0: OPEN (zone status 0x0031)
Zone 0: closed (zone status 0x0030)
```

**CURRENT STATE:**

| ||
|---|---|
|✅|13-Dec-26|

<!-- ✅ 💔 🫥 -->

## T1.4 - Coordinator restart

**Preconditions:** 

- Follow from T1.1 (if successful)

**Steps:** 

1. Reset the devkit (`Ctrl-R` in the monitor, or press the RESET button).
2. Open / close the sensor.

	>Opening/closing the sensor is valuable for making it (as a sleepy device) talk with the network.

**Expected log:**

```
I (487) ezb_node::extras::commissioner: Device started up: already commissioned
```

Open/close lines (see T1.3) appear without a new join: the sensor keeps its CIE address and enrollment.

**CURRENT STATE:**

| ||
|---|---|
|✅|13-Dec-26|

<!-- ✅ 💔 🫥 -->


## T1.5 - Sensor reset (battery off-on)

**Preconditions:** 

- Follow from T1.1 (if successful)

**Steps:** 

1. Open the sensor's battery cover
2. Detach the battery for a moment; reapply

**Expected log:**

```
I (128358) ezb_node::extras::commissioner: New device commissioned or rejoined: 0xa278 (40:30:59:ff:fe:9e:7d:3d)
I (128358) 2_door::my_coordinator: Attribute report (PowerConfig):
I (128363) 2_door::my_coordinator: Battery remaining: 85.0 %
I (128368) 2_door::my_coordinator: Attribute report (PowerConfig):
I (128375) 2_door::my_coordinator: AttrId(256): U8(0) [unrecognized]
I (128380) 2_door::my_coordinator: Attribute report (PowerConfig):
I (128386) 2_door::my_coordinator: Battery voltage: 2.7 V
```	

**CURRENT STATE:**

| ||
|---|---|
|✅|13-Dec-26|

<!-- ✅ 💔 🫥 -->

