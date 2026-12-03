# Changelog

## 0.2.0 — 2026-12-03

- The six processes holding the most memory, with their CPU and GPU sides,
  under the unified memory chart. On the GB10 the GPU memory of a process is
  not in its resident size, so both are added.
- The available memory is shown in the unified memory title, in orange under
  10 % of the total and in red under 5 %.
- A mini window for a corner of the screen: available memory, the memory bar
  and the GPU and CPU loads, always on top, draggable. The MINI button or
  `--mini` opens it; a double-click or its right-click menu brings the full
  window back. The mode and the mini window position are remembered in
  `~/.config/sparkgauge/state`. In mini mode the process ranking is not
  computed.
- The default window is 1120 × 720, so everything fits without scrolling.
- A clearer icon: a gauge whose dial is split like the memory bar.
- The history no longer keeps a copy of the GPU process list in every sample.

## 0.1.0 — 2026-09-23

First version.

- Unified memory split into GPU, CPU, cache and free, with a per-process GPU
  breakdown and a stacked history.
- GPU utilization, temperature, power, clock and performance state via NVML,
  and the processes holding GPU memory.
- CPU usage with per-core bars grouped by cluster (Cortex-X925 and
  Cortex-A725 on the GB10), cluster frequencies and SoC temperature.
- Network and disk throughput over physical devices only.
- One-minute and five-minute history, hover read-outs on every chart.

Download `sparkgauge-0.1.0-linux-aarch64.tar.gz`, extract it and run
`./install.sh`: the prebuilt binary is installed for your user, with an icon
and a launcher entry. Built on Ubuntu 24.04 for aarch64, so it runs on DGX OS
and other recent distributions of the GB10 machines.
