"""Guards for the install-data pool's stale-claim reap (#1195).

A worktree removed with `git worktree remove` leaves its claim marker
behind, and four stale claims block every later setup. The reap must take
a claim whose owner directory is gone, and must never take one whose
owner still exists or one with no owner file at all.
"""
from __future__ import annotations

import os
import subprocess
import tempfile
from pathlib import Path

LIB = Path(__file__).resolve().parents[1] / "lib" / "install-data-pool.sh"


def claim(pool: Path, slot: int, owner: str | None) -> Path:
    claim_dir = pool / f"slot{slot}" / ".claimed"
    claim_dir.mkdir(parents=True, exist_ok=True)
    if owner is not None:
        (claim_dir / "owner").write_text(owner + "\n")
    return claim_dir


def surviving_claims(pool: Path) -> list[int]:
    return [
        slot
        for slot in range(1, 5)
        if (pool / f"slot{slot}" / ".claimed").is_dir()
    ]


def run_reap(pool: Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["bash", "-c", f'source "{LIB}"; install_data_pool_reap_stale_claims'],
        capture_output=True,
        text=True,
        check=False,
        env={**os.environ, "INSTALL_DATA_POOL": str(pool)},
    )


def test_a_claim_whose_owner_is_gone_is_reaped_and_named() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        pool = Path(tmp) / "pool"
        claim(pool, 1, str(Path(tmp) / "removed-worktree"))
        result = run_reap(pool)
        assert result.returncode == 0, result.stderr
        assert "slot1" in result.stderr, result.stderr
        assert surviving_claims(pool) == [], surviving_claims(pool)


def test_a_claim_whose_owner_exists_is_never_reaped() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        pool = Path(tmp) / "pool"
        live = Path(tmp) / "live-worktree"
        live.mkdir()
        claim(pool, 2, str(live))
        result = run_reap(pool)
        assert result.returncode == 0, result.stderr
        assert surviving_claims(pool) == [2], surviving_claims(pool)


def test_a_claim_with_no_owner_file_is_left_alone() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        pool = Path(tmp) / "pool"
        claim(pool, 3, None)
        result = run_reap(pool)
        assert result.returncode == 0, result.stderr
        assert surviving_claims(pool) == [3], surviving_claims(pool)


if __name__ == "__main__":
    test_a_claim_whose_owner_is_gone_is_reaped_and_named()
    test_a_claim_whose_owner_exists_is_never_reaped()
    test_a_claim_with_no_owner_file_is_left_alone()
    print("OK")
