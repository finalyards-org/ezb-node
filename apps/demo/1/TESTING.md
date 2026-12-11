# Demo 1 - Manual testing

Manual test cases for the Light (coordinator) ↔ Switch (router) pair. 

>These are very terse, mainly a checklist for the author.

- Run the commands in the `apps` folder. 
- Compare the logs with the **expected lines** below.


<!-- #consider
## Known gaps (not tested)

These are not implemented in the current code. A test reaching them **panics** (`todo!()`):

|where|what|effect|
|---|---|---|
|`switch/switch_router.rs`|binding to the found light|switch panics after "Binding..."|
|`switch/switch_router.rs`|`on_zcl_event`|switch panics on the first incoming ZCL event|
|`light/main.rs`|`SetAttrValue` (on/off, level, color from the switch)|light panics when steered|

In addition:

- The switch listens to the button *within* its APP signal handler; while it does so, no other Zigbee events
  are processed. (Planned: move button handling to its own task.)
- After a reboot (already commissioned), the switch does not search for the light, nor listen to the button.

So the "button test" of the README is **not** part of these test cases, for now.
-->


## T1.1 - Light forms the network (fresh start)

**Preconditions:** 

- [ ] Light devkit erased: `espflash erase-flash`

**Steps:**

1. `just lr` (pick the Light's port)

**Expected:**

```
Initialize Zigbee stack
Device started up: factory-reset
Formed network successfully: Extended PAN ID: ..., PAN ID: ..., Channel:..., Short Address: 0x0000
Network steering completed.
Network is now open for pairing for 180 seconds.
Network <pan id> is open for 180 seconds
```

**CURRENT STATE:**

| |
|---|
|🫥| <!-- ✅ 💔 🫥 -->


## T1.2 - Switch joins and finds the light

**Preconditions:** 

- T1.1 done (fresh start), the network is still open (within 3 min; else press `Ctrl-R` on the Light's monitor to reset it). 
- Switch devkit erased.

**Steps:**

1. In a second terminal: `just sr` (pick the Switch's port)

**Expected, Switch:**

```
Initialize Zigbee stack
Device started up; factory-reset
Joined network successfully: Extended PAN ID: ..., PAN ID: <same as Light>, Channel:..., Short Address: 0x....
Found color dimmable light device: 0x0000:<ep>
Binding...
```

*...followed by a panic (known gap).*

**Expected, Light:**

```
New device commissioned or rejoined: 0x.... (<switch IEEE address>)
```

<!--
*(unverified)* Possibly also `Device authorized: ...` and `on_commissioning(DeviceAuthorized { ... })`.
-->

**CURRENT STATE:**

| |
|---|
|🫥| <!-- ✅ 💔 🫥 -->



## T2.1 - Light restarts with an existing network

**Preconditions:**

- T1.1 done (no erase in between)

**Steps:**

1. Reset the Light (`Ctrl-R` in its monitor, or press its RESET button).

**Expected:**

```
Initialize Zigbee stack
Device started up: already commissioned
Network steering completed.
Network is now open for pairing for 180 seconds.
```

The PAN ID is the same as in T1.1.

**CURRENT STATE:**

| |
|---|
|🫥| <!-- ✅ 💔 🫥 -->


## T2.2 - Switch joins after restart

**Preconditions:**

- T1.2 done (no erase in between)

**Steps:**

1. Reset the Switch (`Ctrl-R` in its monitor, or press its RESET button).

**Expected:**

>*tbd. from the console*


**CURRENT STATE:**

| |
|---|
|🫥| <!-- ✅ 💔 🫥 -->


## T3.1 - Button works

**Preconditions:**

- Both Light and Switch are up, and bound.

**Steps:**

1. Press BOOT button on Switch

**Expected:**

LED on Light should change color.

>Note. The actual color change matters less. The C example's colors are weird.


**CURRENT STATE:**

| |
|---|
|🫥| <!-- ✅ 💔 🫥 -->

