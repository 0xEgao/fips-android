# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

The first release.

### Added

- **One FIPS node for the whole phone.** The app runs the node in the
  foreground with one switch, without a VPN, and brings it back after a
  reboot or an app update.
- **Phones and computers nearby**, each way with its own switch: the local
  network, Bluetooth LE, Wi-Fi Aware, and a USB cable.
- **Public nodes.** Two of the FIPS project's recommended nodes, picked per
  phone, link it to the wider mesh.
- **Peers added by hand**: an npub and a `host:port`, dialled at every start.
- **Other apps can use the node**, with the user's permission, through the
  client library in `android/client`.
- **A VPN for apps that don't know FIPS**, off by default.
- A test that reads the node's privacy settings back, so a fips update can't
  change them unnoticed. ([#6](https://github.com/Origami74/fips-android/pull/6))

### Fixed

- **A linked iPhone no longer loses its Bluetooth link after two minutes.** An
  iPhone can stop advertising once it is linked. The app took that silence for
  a broken scanner and restarted Bluetooth, which closed the link.
  ([#8](https://github.com/Origami74/fips-android/pull/8))
- **A busy or hostile Wi-Fi can't fill the app's memory.** It now follows at
  most 16 names found on the local network, and keeps the peers it is
  connected to. ([#10](https://github.com/Origami74/fips-android/pull/10))
- **A failure in the native core no longer closes the app.** A panic in
  any call from Kotlin ended the process, and with it the node, every
  attached app's link and the VPN, with nothing in logcat. The call now
  fails on its own, and the panic is logged under the tag `fips`.
