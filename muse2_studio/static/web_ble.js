/**
 * Browser-Native Web Bluetooth Muse 2 / Muse S Direct EEG Driver
 * Enables zero-install live EEG streaming directly in Chrome / Brave / Edge / Android
 * (including when hosted statically on GitHub Pages without a Python backend).
 */
(() => {
  const SERVICE_UUID = 0xfe8d;
  const CONTROL_UUID = "273e0001-4c4d-454d-96be-f03bac821358";
  const EEG_UUIDS = {
    TP9:  "273e0003-4c4d-454d-96be-f03bac821358",
    AF7:  "273e0004-4c4d-454d-96be-f03bac821358",
    AF8:  "273e0005-4c4d-454d-96be-f03bac821358",
    TP10: "273e0006-4c4d-454d-96be-f03bac821358",
  };

  function encodeCmd(cmd) {
    const str = cmd + "\n";
    const bytes = new Uint8Array(str.length + 1);
    bytes[0] = str.length;
    for (let i = 0; i < str.length; i++) bytes[i + 1] = str.charCodeAt(i);
    return bytes;
  }

  function decodeEegPacket(dv) {
    const samples = [];
    for (let i = 2; i < 20; i += 3) {
      const b0 = dv.getUint8(i), b1 = dv.getUint8(i + 1), b2 = dv.getUint8(i + 2);
      const s0 = (b0 << 4) | (b1 >> 4);
      const s1 = ((b1 & 0x0f) << 8) | b2;
      samples.push((s0 - 2048) * 0.48828125, (s1 - 2048) * 0.48828125);
    }
    return samples;
  }

  let device = null;
  let keepAliveTimer = null;

  async function connectWebBLE(onSamples) {
    if (!navigator.bluetooth) throw new Error("Web Bluetooth is not supported in this browser");
    device = await navigator.bluetooth.requestDevice({
      filters: [{ services: [SERVICE_UUID] }],
      optionalServices: [SERVICE_UUID],
    });
    const server = await device.gatt.connect();
    const service = await server.getPrimaryService(SERVICE_UUID);
    const ctrl = await service.getCharacteristic(CONTROL_UUID);

    for (const [ch, uuid] of Object.entries(EEG_UUIDS)) {
      const char = await service.getCharacteristic(uuid);
      await char.startNotifications();
      char.addEventListener("characteristicvaluechanged", (e) => {
        const samples = decodeEegPacket(e.target.value);
        if (onSamples) onSamples(ch, samples);
      });
    }

    await ctrl.writeValueWithoutResponse(encodeCmd("h"));
    await new Promise((r) => setTimeout(r, 60));
    await ctrl.writeValueWithoutResponse(encodeCmd("p21"));
    await new Promise((r) => setTimeout(r, 60));
    await ctrl.writeValueWithoutResponse(encodeCmd("d"));

    keepAliveTimer = setInterval(() => {
      ctrl.writeValueWithoutResponse(encodeCmd("k")).catch(() => {});
    }, 2500);

    return device.name || "Muse (Web BLE)";
  }

  function disconnectWebBLE() {
    if (keepAliveTimer) { clearInterval(keepAliveTimer); keepAliveTimer = null; }
    try { device?.gatt?.disconnect(); } catch (_) {}
    device = null;
  }

  window.BrainMuseumWebBLE = { connect: connectWebBLE, disconnect: disconnectWebBLE };
})();
