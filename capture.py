"""Renode capture sequence for Sacred Geometry (not yet run).

Run from xous-dev-toolkit:
    python3 scripts/renode_capture.py --app sacred --script ../precursor-sacred/capture.py

Contract: run(ctl, outdir) -> number of failed steps. The app is already launched.
"""
import os


def run(ctl, outdir) -> int:
    failures = 0

    def shot(name):
        nonlocal failures
        if not ctl.try_screenshot(os.path.join(outdir, name)):
            failures += 1

    ctl.sleep(3.0)
    shot("01_compass.png")
    ctl.inject_line("")                 # finish at once
    ctl.sleep(1.0)
    shot("02_seed_of_life.png")
    for name in ("03_flower_of_life.png", "04_metatron.png", "05_sri_yantra.png"):
        ctl.timed_key("Right", after=1.0)
        ctl.inject_line("")
        ctl.sleep(1.0)
        shot(name)
    ctl.timed_key("Up", after=1.0)      # the square with four gates
    shot("06_gates.png")
    return failures
