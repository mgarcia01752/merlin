# Mixed upstream burst profiles at 50 kHz

Open `workbench.merlin.json` from the Workbench File menu. The upstream session
opens idle. Start runs a scheduled burst from one simulated cable modem through
an ideal channel to the CMTS receiver. Open PRBS-RX for recovered bits and FEC
outcomes. The example uses synthetic configuration and unity pre-equalization.

The companion `basic.json` selects carrier centers from 58 MHz inclusive to
82 MHz exclusive. An excluded band and an unused band split the physical
allocation. IUC 5 schedules 16-QAM with two frequency overrides, 64-QAM and
256-QAM. IUC 13 advertises QPSK. Inspecting another profile leaves the scheduled
profile unchanged. This recipe, its generated canonical base and the accepted
configuration are embedded in the saved project.

[Upstream examples](../README.md)
