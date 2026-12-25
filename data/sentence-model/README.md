# Sentence model

These files are [Samdei Type Mini v4.0](https://huggingface.co/samdei/samdei-type-mini), revision `26b97d4d30f8490926726cf1b70e821245a2655e`, by the Samdei Type Authors, under the Apache License 2.0. Their notice is in `NOTICE`. Only the names were changed. The app contains them, so they work offline.

| File | Original | SHA-256 |
|---|---|---|
| `encoder.onnx` | `onnx/encoder_kv.int8.onnx` | `78a84190e2cff005e34b64cc0c8e5cc15420feb456a850f8a70430bfa5ae9658` |
| `decoder.onnx` | `onnx/decoder_step.int8.onnx` | `ca791897d8bb30b380bddcc5b0a1a1332d7a38bf44903f556d3fa69547f342d1` |
| `letters.json` | `onnx/vocab.json` | `27dd60aa791eeb7741f160b0ffb7b29795611b8205e6f7e8debba91465f74834` |

`crates/sentence-model` runs them. See [ADR 15](../../docs/ADR/0015-sentence-model.md).
