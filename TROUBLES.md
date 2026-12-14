# Troubleshooting

## `raw` fails to build

>This is likely not to re-occur, unless you change the crate name, or the line below.

```
ESP_IDF_SYS_ROOT_CRATE = "ezb-node"
```

If this reference (`.cargo/config.espidf.toml`) were not correct, the build *keeps on building* and eventually fails at the `Makefile` portion of `raw`:

```
$ make manual
Makefile:68: *** No 'managed_components' pulled by Rust build.  Stop.
```

Keep an eye on the ESP-IDF build configuration (it's good to do, anyhow), ensuring `esp-zigbee-lib` is listed among the components.
