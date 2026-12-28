# MQTT (Mosquitto + MQTTX)

**Profile** `mqtt` · **toggle** `LDS_ENABLE_MQTT` · **image** `eclipse-mosquitto:2.0.22`

Broker MQTT Eclipse Mosquitto 2.0 plus client web MQTTX. MQTT native di `1883`, MQTT-over-WebSocket di `9001`.

| | |
| --- | --- |
| **Dari host** | `localhost:4442` · WS `:4443` · client `:4444` |
| **Dari `lds-network`** | `mosquitto:1883` · WS `:9001` |
| **UI web** | `mqtt.test` / `localhost:4444` (MQTTX web client) |

## Mulai cepat

```bash
MQTT_URL=mqtt://mosquitto:1883        # dari container
MQTT_URL=mqtt://localhost:4442        # dari host
MQTT_WS_URL=ws://localhost:4443
```

## Data & reset

Named volume `mosquitto-data` (config bind-mount).

Reset: `./lds.sh down mqtt -v`

## Catatan

- Satu broker melayani topik tak terbatas — tanpa setup per app.
- MQTTX adalah UI client, bukan dashboard broker; config broker ada di `configs/mosquitto/mosquitto.conf`.
- Tidak kompatibel dengan protokol Pusher/Centrifuge — pakai untuk pub-sub gaya perangkat/IoT.

- MQTT-over-WebSocket memakai path `/` di `9001` (host `:4443`); MQTT native di `1883`.
- Batas: `MOSQUITTO_MEM_LIMIT` (default `128m`), `MQTTX_MEM_LIMIT` (default `128m`).

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
