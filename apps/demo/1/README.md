# Demo 1 - Light and Switch


This is 1-to-1 the same as the C side `examples/home_automation_devices` > `color_dimmable_light` and `color_dimmer_switch` pair. This allows us to **compare the implementations, execute them across** (one node C, another Rust), and if something is broken, debug with the C code as a reference.

## Overview

<!-- tbd. Consider a picture of two devkits, powered on their own, LED showing
-->

The demo uses two ESP32-C6 boards:

|name|Zigbee&nbsp;role|provides|
|---|---|---|
|Light|controller|establishing the network; providing access to its multicolored LED|
|Switch|router|finding the light and steering; reads the BOOT button|

Once you press `BOOT` on the Switch device, the light of the Light device should change hue and brightness.

>🚨 WARNING!  The LED light on ESP32-C6 can be **BRIGHT**. To protect your eye sight:
>
>- do not bring the device near your face
>- do not stare directly at it
>- place e.g. a paper sticker or rubber pad to diffuse the light!

### Binding

Binding the devices uses an "open" key (`"Zigbee09Alliance"`), i.e. there's a window (180s) that the `light` controller keeps the network open and *any* device with a suitable profile (a switch) will be able to join it.

This binding can happen in two ways:

- factory setup (1st time): the device's NVS (non-volatile storage) is empty; it does the binding and stores information of the counterpart in its NVS memory.
- already bound (2..Nth time): booting up, the device finds binding information within its NVS and looks for exactly that device.  

<!-- tbd. Once bringing SLED in, and having multiple modes: 

Switch: 
- looking for a network (white ping)
- bound (green ping every X secs)

Light: 
- network is open for joining (blue pulse)
- network is empty (magenta pulse)
- network is ready; waiting for a button (green pulse)
- light mode: light itself

While the light is used differently from C, the nodes are still cross compatible with C implementations.
-->


## Preparation

Have two ESP32-C6 ready and connected to your computer.

```
$ espflash board-info
[...]
[2026-12-08T15:39:30Z INFO ] Please select a port
❯ /dev/ttyUSB1 - CP2102N USB to UART Bridge Controller
  /dev/ttyUSB0 - CP2102N USB to UART Bridge Controller
```

Pick one. It does not matter which device you flash first - just remember which you chose.

>Note: The designation for the device can be either `ttyUSB{n}` or `ttyASU{n}`, depending on which port of the devkit you used. Both should work.


### Erase the device(s)

```
$ espflash erase-flash
```

This is necessary on your first start, for **both the devices**.

You can skip it on later runs: in that case the *code* gets flashed on the device but their pairing remains from the first time you joined them. To test forming the network, you must erase the flashes.


## Flash the Light

```
$ just lr
[...]
I (1668) ezb_node::node::commissioner: Network 26946 is open for 180 seconds
```

>Hint: If you run out of the 3 minutes, press `Ctrl-R` to reset the devkit.


## Flash the Switch

Use a second terminal session for this.

```
$ just sr
[...]
```

This time, pick the other device. :)

## Button test

Press `BOOT` on the Switch device. Did the light on the "Light bulb" react?

This proves Zigbee connection works. 


## Next..

Once flashed, the boards can operate on your own.

You can detach them from your computer. Charge them e.g. off a power bank! 🔋 

When restarting, the network should get auto-created and joined, and the button should still work!

