# Full-width upstream IUC Performance

Each file is a complete one-modem upstream experiment inside the 5–204 MHz high split. Choose **File → Open**, select a project, press **Start**, then open **CMTS Receiver → IUC Performance**. Each file requests exactly 1,048,576 bytes. Its five advertised profiles cover the same frequencies. Only the selected IUC transmits.

| Selected IUC | Modulation | 25 kHz project | 50 kHz project |
| ---: | --- | --- | --- |
| 9 | 2048-QAM | [iuc-09.merlin.json](25khz/iuc-09.merlin.json) | [iuc-09.merlin.json](50khz/iuc-09.merlin.json) |
| 10 | 1024-QAM | [iuc-10.merlin.json](25khz/iuc-10.merlin.json) | [iuc-10.merlin.json](50khz/iuc-10.merlin.json) |
| 11 | 512-QAM | [iuc-11.merlin.json](25khz/iuc-11.merlin.json) | [iuc-11.merlin.json](50khz/iuc-11.merlin.json) |
| 12 | 256-QAM | [iuc-12.merlin.json](25khz/iuc-12.merlin.json) | [iuc-12.merlin.json](50khz/iuc-12.merlin.json) |
| 13 | 16-QAM | [iuc-13.merlin.json](25khz/iuc-13.merlin.json) | [iuc-13.merlin.json](50khz/iuc-13.merlin.json) |

The nominal channel extends from 85 to 181 MHz. The 237 complete minislots occupy 94.8 MHz. With the common FFT origin of 81.8 MHz, the active centers are 85.600–180.375 MHz at 25 kHz and 85.600–180.350 MHz at 50 kHz. The selected unboosted pilot patterns are 8 and 1 respectively.

The projects embed a synthetic, seeded CCAP-OSSI upstream RxMER capture with a 32 dB target mean and a −4 dB tilt. Each spacing shares one realization across all five IUCs. The configured reference and the measured post-equalization MER have separate traces. The FEC counters cover whole codewords. BER uses independently compared meaningful bits. Read it together with the unverified-bit count, particularly at 2048-QAM.

[Scientific inputs and native execution results](../../../../docs/development/features/profile-performance/full-width-validation.md)
