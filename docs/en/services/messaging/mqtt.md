# MQTT (Mosquitto + MQTTX)

**Profile** `mqtt` · **toggle** `LDS_ENABLE_MQTT` · **image** `eclipse-mosquitto:2.0.22`

Eclipse Mosquitto 2.0 MQTT broker plus the MQTTX web client. Native MQTT on `1883`, MQTT-over-WebSocket on `9001`.

| | |
| --- | --- |
| **From the host** | `localhost:4442` · WS `:4443` · client `:4444` |
| **From `lds-network`** | `mosquitto:1883` · WS `:9001` |
| **Web UI** | `mqtt.test` / `localhost:4444` (MQTTX web client) |

## Quick start

```bash
MQTT_URL=mqtt://mosquitto:1883        # from a container
MQTT_URL=mqtt://localhost:4442        # from the host
MQTT_WS_URL=ws://localhost:4443
```

## Data & reset

Named volume `mosquitto-data` (config bind-mounted).

Reset: `./lds.sh down mqtt -v`

## Notes

- One broker serves unlimited topics — no per-app setup.
- MQTTX is a client UI, not a broker dashboard; the broker config lives in `configs/mosquitto/mosquitto.conf`.
- Not compatible with Pusher/Centrifuge protocols — use it for devices/IoT style pub-sub.

- MQTT-over-WebSocket uses path `/` on `9001` (host `:4443`); native MQTT is `1883`.
- Caps: `MOSQUITTO_MEM_LIMIT` (default `128m`), `MQTTX_MEM_LIMIT` (default `128m`).

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
