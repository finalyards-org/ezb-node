# Demo 2 - Manual testing

Manual test cases for the IAS CIE coordinator (devkit) + Wiser CCT591011 door/window sensor. 

>These are very terse, mainly a checklist for the author.

- Run the commands in the `apps` folder. 
- Compare the logs with the **expected lines** below.


## Operating the sensor

**triple press**

- LED blinks orange 🟧 🟧 🟧 ~30 s

	The sensor tries to join using its **current network information**. 
	Enough when it has dropped from the *same* network.

**triple press + long press** (~10 s, until LED is red 🟥)

- *tbd. describe LEDs here*

	**FACTORY RESET**: the sensor forgets its network.
	Needed for "first time" testing.


## T1.1 - Fresh start: sensor joins and enrolls

**Preconditions:**

- devkit erased (`espflash erase-flash`)
- sensor factory reset (see above)
- the sensor's install code is in `demo/2/app.toml`

**Steps:**

1. `just dr`
2. Wait for "Network is now open for pairing". 
3. Triple press the sensor's button.

**Expected, startup:**

```
Initialize Zigbee stack
Device started up: factory-reset
Formed network successfully: Extended PAN ID: ..., PAN ID: ..., Channel:..., Short Address: 0x0000
Network steering completed.
Network is now open for pairing for 180 seconds.
```

**Expected, sensor joins:** <!-- tbd. edit: (the sensor's LED stays green for a moment): -->

```
New device commissioned or rejoined: 0x.... (40:30:59:ff:fe:9e:7d:3d)
Device authorized: 0x.... (40:30:59:ff:fe:9e:7d:3d)
Writing our IEEE address (...) as IAS CIE address to 0x...., ep 1
Write Attributes response: WriteAttrResp { ... variables: [Success] }
Zone Enroll Request: zone type 0x0015, manufacturer 0x105e; accepting as zone 0
Zone 0: closed (zone status 0x0030)
```

**CURRENT STATE:**

| |
|---|
|🫥| <!-- ✅ 💔 🫥 -->


## T1.2 - Battery reports

**Preconditions:**

- Follow from T1.1 (if successful)

**Expected:**

```
Configure Reporting (PowerConfig): success
Battery voltage: <x.y> V
Battery remaining: <n.n> %
```

<!-- #hidden @claude:
>Check here: battery setup now happens at the same moment as the IAS CIE address write. If these lines are
>missing (or "failed" appears), the timing may need to change (earlier, it was done at "Zone Enroll Request").
-->

**CURRENT STATE:**

| |
|---|
|🫥| <!-- ✅ 💔 🫥 -->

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

| |
|---|
|🫥| <!-- ✅ 💔 🫥 -->

## T1.4 - Coordinator restart

**Preconditions:** 

- Follow from T1.1 (if successful)

**Steps:** 

1. Reset the devkit (`Ctrl-R` in the monitor, or press the RESET button).
2. Open / close the sensor.

	Opening/closing the sensor is valuable for making it (as a sleepy device) talk with the network.

**Expected:**

```
Device started up: already commissioned
```

Open/close lines (T2.3) appear without a new join: the sensor keeps its CIE address and enrollment.

**CURRENT STATE:**

| |
|---|
|🫥| <!-- ✅ 💔 🫥 -->


## T1.5 - Sensor reset (battery off/on)

**Preconditions:** 

- Follow from T1.1 (if successful)

**Steps:** 

1. Open the sensor's battery cover
2. Detach the battery for a moment; reapply
3. Observe:

	>*tbd. Mark console output here*
	
4. Open and close the magnet

**Expected:**

```
Zone 0: OPEN (zone status 0x0031)
Zone 0: closed (zone status 0x0030)
```


**CURRENT STATE:**

| |
|---|
|🫥| <!-- ✅ 💔 🫥 -->

