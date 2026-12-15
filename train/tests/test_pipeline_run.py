"""The retrain-all runner: markers, fail fast, seeds apart, stalls, resume."""

import sys
from pathlib import Path

from docta_train.pipeline.plan import Step
from docta_train.pipeline.run import Runner, resumed

PY = sys.executable


def step(tmp: Path, name: str, code: str, seed=None, needs=(), resume=None) -> Step:
    return Step(name, ((PY, "-c", code),), tmp / "done" / name, tmp / "logs" / f"{name}.log",
                seed, needs, resume)  # fmt: skip


def runner(alerts, **kw):
    return Runner(notify=alerts.append, poll=0.05, **kw)


def test_steps_run_in_order_and_leave_a_marker(tmp_path):
    out = tmp_path / "out.txt"
    a = step(tmp_path, "a", f"open({str(out)!r}, 'a').write('a')")
    b = step(tmp_path, "b", f"open({str(out)!r}, 'a').write('b')")
    report = runner([]).run([a, b])
    assert out.read_text() == "ab"
    assert a.done.exists() and b.done.exists()
    assert report.failed == [] and report.skipped == []


def test_a_step_already_done_is_not_run_again(tmp_path):
    out = tmp_path / "out.txt"
    a = step(tmp_path, "a", f"open({str(out)!r}, 'a').write('a')")
    a.done.parent.mkdir(parents=True)
    a.done.touch()
    runner([]).run([a])
    assert not out.exists()


def test_a_shared_step_failing_stops_the_run_and_alerts(tmp_path):
    alerts = []
    bad = step(tmp_path, "worldgen", "raise SystemExit(3)")
    after = step(tmp_path, "evaluate-s1", "pass", seed=1)
    report = runner(alerts).run([bad, after])
    assert report.failed == ["worldgen"] and report.stopped
    assert not after.done.exists()
    assert any("worldgen" in a for a in alerts)


def test_one_seed_failing_leaves_the_other_seeds_running(tmp_path):
    alerts = []
    s1 = step(tmp_path, "evaluate-s1", "raise SystemExit(1)", seed=1)
    s2 = step(tmp_path, "evaluate-s2", "pass", seed=2)
    loop1 = step(tmp_path, "loop-test-s1", "pass", seed=1, needs=("evaluate-s1",))
    loop2 = step(tmp_path, "loop-test-s2", "pass", seed=2, needs=("evaluate-s2",))
    report = runner(alerts).run([s1, s2, loop1, loop2])
    assert report.failed == ["evaluate-s1"] and report.skipped == ["loop-test-s1"]
    assert s2.done.exists() and loop2.done.exists() and not report.stopped
    assert any("evaluate-s1" in a for a in alerts)


def test_a_silent_step_is_reported_stalled_then_stopped(tmp_path):
    alerts = []
    quiet = step(tmp_path, "evaluate-s1", "import time; time.sleep(30)", seed=1)
    report = runner(alerts, stall=0.3, kill_after=0.6).run([quiet])
    assert report.failed == ["evaluate-s1"]
    assert any("stalled" in a for a in alerts)


def test_a_fit_with_a_checkpoint_resumes_for_the_epochs_left(tmp_path):
    argv = ("python", "-m", "docta_train.fit", "--epochs", "8", "--seed", "1")
    (tmp_path / "last.pt").touch()
    assert resumed(argv, tmp_path, epoch_of=lambda _: 3) == (
        "python", "-m", "docta_train.fit", "--epochs", "5", "--seed", "1", "--resume",
    )  # fmt: skip
    assert resumed(argv, tmp_path, epoch_of=lambda _: 8) is None  # nothing left to train
    assert resumed(argv, tmp_path / "none", epoch_of=lambda _: 0) == argv


def test_a_failed_fit_is_tried_again_from_its_checkpoint(tmp_path):
    flag = tmp_path / "flag"
    code = f"import os,sys; p={str(flag)!r}\nif not os.path.exists(p): open(p,'w'); sys.exit(1)"
    fit = step(tmp_path, "evaluate-s1", code, seed=1, resume=tmp_path / "ckpt")
    report = runner([], tries=2).run([fit])
    assert report.failed == [] and fit.done.exists()


def test_a_silent_but_busy_step_is_not_stalled(tmp_path):
    # A fit logs once an epoch: silence with the CPU working is not a stall.
    # Linux's ps counts CPU time in whole seconds, so the windows span several.
    alerts = []
    code = "import time\nt=time.time()\nwhile time.time()-t<5: pass"
    busy = step(tmp_path, "evaluate-s1", code, seed=1)
    report = Runner(notify=alerts.append, poll=0.2, stall=2.5, kill_after=4.0).run([busy])
    assert report.failed == [] and not any("stalled" in a for a in alerts)


def test_stopping_a_step_stops_the_processes_it_started(tmp_path):
    pid = tmp_path / "pid"
    code = (f"import subprocess,time; p=subprocess.Popen(['sleep','30']); "
            f"open({str(pid)!r},'w').write(str(p.pid)); time.sleep(30)")  # fmt: skip
    quiet = step(tmp_path, "evaluate-s1", code, seed=1)
    runner([], stall=0.3, kill_after=0.8, tries=1).run([quiet])
    import os
    import time

    time.sleep(0.2)
    child = int(pid.read_text())
    try:
        os.kill(child, 0)
        alive = True
    except ProcessLookupError:
        alive = False
    assert not alive


def test_a_step_that_exits_cleanly_without_its_outputs_fails(tmp_path):
    ok = step(tmp_path, "evaluate-s1", "pass", seed=1)
    ok = Step(ok.name, ok.commands, ok.done, ok.log, 1, outputs=(tmp_path / "epoch-8.pt",))
    report = runner([], tries=1).run([ok])
    assert report.failed == ["evaluate-s1"] and not ok.done.exists()


def test_any_step_is_tried_again(tmp_path):
    flag = tmp_path / "flag"
    code = f"import os,sys; p={str(flag)!r}\nif not os.path.exists(p): open(p,'w'); sys.exit(1)"
    read = step(tmp_path, "read-s1", code, seed=1)
    report = runner([], tries=2).run([read])
    assert report.failed == [] and read.done.exists()
