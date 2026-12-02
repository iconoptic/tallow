# C: MCU firmware

## C1 Build the MCU firmware on the Pi

- **Tier:** Grok 4.7 `med`. **Pi:** build (`make` in `~/klipper` and file copies only. No flashing, and no service restarts).
- **Needs:** B2.
- **Files:** `tools/printer.sh` (`fw-fetch`), new `printer/ender3/firmware.config`, `docs/devices/creality-ender3-v422.md` (`## Firmware build`).
- **Why on the Pi:** the MCU build must come from the same Klipper checkout the host runs. MainsailOS pins that checkout, and the Pi's own tree is the only one guaranteed to match.
- **Do, over SSH:**
  1. `cd ~/klipper && make clean`
  2. Write `~/klipper/.config` without the interactive menu: copy `printer/ender3/firmware.config` over, then `make olddefconfig`. For the first build, write `firmware.config` with `make menuconfig` answers as `CONFIG_` lines, then run `olddefconfig` and save the result back into the repo. The answers:
     - Enable extra low-level configuration options: **yes**
     - Micro-controller Architecture: **STMicroelectronics STM32**
     - Processor model: **STM32F103** (correct for the GD32F303)
     - Only 10KiB of RAM: **no**
     - Disable SWD at startup: **yes** (GD32F303, decision S5)
     - Bootloader offset: **28KiB bootloader**
     - Clock Reference: **8 MHz crystal**
     - Communication interface: **Serial (on USART1 PA10/PA9)**. Not USB.
     - Baud rate: **250000**
     - Everything else: default.
     After `olddefconfig`, check that `.config` has `CONFIG_MACH_STM32F103=y`, `CONFIG_STM32_FLASH_START_7000=y`, `CONFIG_STM32_CLOCK_REF_8M=y`, `CONFIG_STM32_SERIAL_USART1=y`, `CONFIG_SERIAL_BAUD=250000`, and `CONFIG_STM32F103GD_DISABLE_SWD=y`. Those symbol names are from Klipper's `src/stm32/Kconfig`. If one is not in the Pi's tree, read that file on the Pi, use the real name, and say so.
  3. `make -j4`
  4. Name the image `ender3-<YYYYmmdd-HHMM>.bin`. The Creality bootloader skips a file name it has already flashed.
  5. `tools/printer.sh fw-fetch` copies `out/klipper.bin` (renamed), `out/klipper.dict`, and `.config` into `data/printer/fw/<name>/` on `rustlan` (gitignored), with `sha256sum` of each, and writes `BUILD.md` there: Klipper commit, date, file name, size.
- **Sanity:** the `.bin` is about 30 KB. At 60 KB or more, a menuconfig answer is wrong. Stop and recheck.
- **Done when:** `data/printer/fw/<name>/` holds the four files. `printer/ender3/firmware.config` is in the tree. `git -C ~/klipper rev-parse HEAD` on the Pi equals `KLIPPER_COMMIT` in `host.env`. The device note's `## Firmware build` has the date, the commit, the name, the size, and the answers above. Give the user the `.bin` path for [U3](user-actions.md#u3-prepare-the-flash-card).
- **Stop if:** the Pi's checkout is dirty (`git status --porcelain` prints anything other than the ignored `.config`/`out/`). Report it, and build nothing.

**Done (2026-11-18).** `git -C ~/klipper status --porcelain` on the Pi was empty, and `HEAD` was `77d5d942ed2fb6d3f688114f68d236ccd391bda7`, matching `KLIPPER_COMMIT`. `make clean`, then `printer/ender3/firmware.config` copied to `~/klipper/.config`, then `make olddefconfig`. The six symbols were set: `CONFIG_MACH_STM32F103=y`, `CONFIG_STM32_FLASH_START_7000=y`, `CONFIG_STM32_CLOCK_REF_8M=y`, `CONFIG_STM32_SERIAL_USART1=y`, `CONFIG_SERIAL_BAUD=250000`, `CONFIG_STM32F103GD_DISABLE_SWD=y`. `CONFIG_SERIAL_BAUD` is in `src/Kconfig`; the other five are in `src/stm32/Kconfig`. The 10KiB option is `CONFIG_MACH_STM32F103x6` and is not set. `make -j4` wrote `out/klipper.bin` at 38460 bytes. `tools/printer.sh fw-fetch` wrote `data/printer/fw/ender3-20261118-1908/` (the bin, `klipper.dict`, `.config`, `BUILD.md`). Porcelain was empty again after the build. `bash -n tools/printer.sh` passed. `.venv/bin/python -m unittest -v tools.tests.test_printer_tool` printed `Ran 5 tests` and `OK`.
