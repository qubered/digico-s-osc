# OSC wire format

A line such as `/channel/2/fader ,f -12.0` is decoded notation. Sending those characters as one UDP string will not produce a standard OSC message.

## Construct a message

1. Encode the address as a NUL-terminated OSC string. Pad with zeros to a multiple of four bytes.
2. Encode the type list as a second padded string beginning with a comma.
3. Append arguments in tag order. Numeric payloads are big-endian. Send the complete message as one UDP datagram.

| Tag string | Payload | Example |
|---|---|---|
| `,` | None | GP fader query, Pad query ending in `/?`, or an explicit trigger |
| `,f` | IEEE 754 float32 | Pad mute on is 1.0 |
| `,i` | Signed 32-bit integer | Mode code or snapshot number |
| `,s` | Padded OSC string | A channel name with spaces remains one argument |
| `,T` or `,F` | No payload bytes | Native GP boolean |
| `,ifif` | Two integer and float pairs | Possible meter encoding, not established by the transcript |

For a GP input 2 fader report at −12 dB the 28-byte packet is:

```text
2f 63 68 61 6e 6e 65 6c 2f 32 2f 66 61 64 65 72
00 00 00 00 2c 66 00 00 c1 40 00 00
```

The address has 16 characters and requires four more bytes for termination and padding. The tag consumes four bytes. The final four encode −12. A query drops the float and replaces the tag string with `2c 00 00 00`. Try the [interactive fader packet](/) to change the channel, direction and protocol.

## Value conversions

| Quantity | Convert for transmission | Example |
|---|---|---|
| Signed pan to Pad | (signed + 1) / 2 | −0.5 becomes 0.25 |
| Pad pan to signed | 2 × Pad − 1 | 0.75 becomes +0.5 |
| Milliseconds to seconds | ms / 1000 | 0.5 ms becomes 0.0005 s |
| kHz to Hz | kHz × 1000 | 2.5 kHz becomes 2500 Hz |
| Companion normalised float | (value − min) / (max − min) | −12 dB on −90…+10 becomes 0.78 |
| Normalised float back to units | min + fraction × (max − min) | 0.78 on that range becomes −12 dB |

Match the console’s OSC command editor before normalising. The same 0.78 on −150…+10 yields −25.2 dB. A mismatched range changes the actual mix. The Companion conversion applies to bounded floats, not integer enumerations. Pad faders use dB. Do not apply the SD normalised fader curve.

## Receiver compatibility

Companion auto starts with true/false tags and follows the latest incoming boolean encoding. Integer 0/1 and lowercase strings "true"/"false" are its alternatives. HiJack's Pad receiver accepts boolean tags, integers and finite floats for toggles. Send float 0.0 or 1.0 for those Pad controls. Keep enum fields and masks as integers.

Handle standard OSC bundles by walking their size-prefixed elements and preserving order. The Pad client also tries a bare NUL-terminated padded address and optional inline text after standard decoding fails. That fallback can split names on spaces. Preserve the original bytes for ambiguous cases. Refuse malformed lengths and non-finite numeric state.

The [OSC 1.0 specification](https://opensoundcontrol.stanford.edu/spec-1_0.html) defines the packet layout. The [Pad client implementation](https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/src/osc/ipad_client.rs) shows the additional fallback.
