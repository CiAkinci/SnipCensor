# Bundled OCR models

`text-detection.onnx` and `text-recognition.onnx` are the unmodified pre-trained
models of the [ocrs](https://github.com/robertknight/ocrs) project by Robert
Knight, trained on [HierText](https://github.com/google-research-datasets/hiertext)
and synthetic data.

They are licensed under
[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), **not** under
this repository's MIT licence. The model card is at
<https://huggingface.co/robertknight/ocrs>.

| File | SHA-256 |
| --- | --- |
| `text-detection.onnx` | `a917b23dbd9524b465df7e922641b3ff2981623df4ded5a0234004ef2fee7cfe` |
| `text-recognition.onnx` | `86c145c2edb96c8caed5b1ebb8f44d706408922211451c309c625157dd6061c5` |

They are compiled into the binary. SnipCensor never downloads a model.
