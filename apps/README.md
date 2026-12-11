# Apps

Runnable programs to showcase the `ezb-node`.

```
├── demo
│   ├── 1
│   │   ├── light/...
│   │   └── switch/...
│   └── 2
│       ├── app.toml
│       ├── ias_coordinator.rs
│       └── main.rs
├── partitions.csv
├── sdkconfig.defaults
└── src/...
```

>Note: `src` is only there for sharing code that is common to all the apps.


## Requirements

||ESP32&#8209;C6 devkits|Zigbee devices used|key policy&nbsp;<sup>`*`</sup>|
|---|---|---|---|
|**Demo 1** - light and switch|2 pc|none|open|
|**Demo 2** - door/window sensor|1 pc|Schneider Electric / Wiser [Door/window sensor CCT591011](https://www.zigbee2mqtt.io/devices/CCT591011_AS.html) |closed|

<small>`|*|`: By "closed" key policy, we mean the coordinator carries a list of allowed devices. This corresponds to `install_code_policy: true` in the C SDK. Likewise, "open" means known keys (`"Zigbee09Alliance"`) are enough to join a network.</small>

>📜 For detailed information about each of the demos, see their respective READMEs.

### Setting up `espflash`

To flash the applications on your devkit(s), you'll need the `espflash` tool.

```
$ espflash board-info
[...]
Chip type:         esp32c6 (revision v0.2)
Crystal frequency: 40 MHz
Flash size:        4MB
Features:          WiFi 6, BT 5
MAC address:       fc:01:2c:f9:04:38
[...]
```

#### Alternatives (optional)

You can also use `idf.py` if you have the target device directly connected (not using a VM). If so, use the one provided by the `esp-idf-sys` installation:

```
$ find ~/.espressif/ -name idf.py
/home/lima/.espressif/esp-idf/v6.0.3/tools/idf.py
```

>You might also need to go through other hoops. See `_mc/README.md` for inspiration.


## Build and run

These steps are pretty similar across all of the demos. 

⚠️ Be aware that **any information you have on the devkit will be erased** by the flashing. This includes prior Zigbee network pairings.

Let's go!


### Build

```
$ just lb
```

This builds the application, and its dependencies.

>If you haven't already, it also downloads the whole ESP-IDF toolchain from the Internet.


### Run

```
$ just lr
[...]
```

This launches a certain demo.

For other demos, variate the commands (e.g. `db`, `dr` for demo 2). See `Justfile` for details.


## Demos

You might want to check the specific instructions for a certain demo:

- [demo/1/README.md](demo/1/README.md)
- [demo/2/README.md](demo/2/README.md)

These describe how to set them up, what hardware is needed, and what to expect when they run.


<!--
## Using in your application

*tbd.*
-->
