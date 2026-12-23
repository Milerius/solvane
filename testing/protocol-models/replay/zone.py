"""Run private actor and HTTP replays against the binary-only server-zone crate.

Use Cargo's locked test artifacts as in db.py. Only the two test modules get
extra child modules in the disposable source copy. No product file is edited.
"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib

replay = Path(__file__).resolve().parent
root = replay.parents[2]
zone = root / "crates/server-zone"


def dependencies():
    spec = tomllib.loads((zone / "Cargo.toml").read_text())
    names = {name.replace("-", "_") for name in spec["dependencies"] | spec["dev-dependencies"]}
    build = subprocess.check_output([
        "cargo", "test", "--locked", "-p", "server-zone", "--no-run",
        "--message-format=json-render-diagnostics",
    ], text=True)
    libs = {name: set() for name in names}
    dirs = set()
    for line in build.splitlines():
        row = json.loads(line)
        if row["reason"] != "compiler-artifact":
            continue
        dirs.update(Path(f).parent for f in row["filenames"])
        name = row["target"]["name"]
        if name in libs:
            libs[name].update(Path(f) for f in row["filenames"] if f.endswith(".rlib"))
    args = []
    for name in sorted(libs):
        if len(libs[name]) != 1:
            raise RuntimeError(f"Expected one test artifact for {name}, got {libs[name]}")
        lib, = libs[name]
        args.extend(["--extern", f"{name}={lib}"])
    for folder in sorted(dirs):
        args.extend(["-L", f"dependency={folder}"])
    return args


def run(tmp):
    src = tmp / "test/zone/src"
    shutil.copytree(zone / "src", src)
    # The server embeds its runtime metadata and the lore pack at compile time.
    for folder in ("assets", "data"):
        (tmp / folder).symlink_to(root / folder, target_is_directory=True)
    for module in ("auth_http", "world_room"):
        with (src / module / "tests.rs").open("a") as source:
            path = json.dumps(str(replay / f"{module}.rs"))
            source.write(f'\n#[path = {path}]\nmod formal_replay;\n')

    test = tmp / "zone-replay"
    env = dict(os.environ, CARGO_MANIFEST_DIR=str(zone))
    subprocess.run([
        "rustc", "--edition=2024", "--test", "-Dwarnings", src / "main.rs",
        "-o", test, *dependencies(),
    ], check=True, env=env)
    content = tmp / "tables"
    shutil.copytree(root / "data/content", content)
    env["SOLVANE_CONTENT_DIR"] = str(content)
    cases = [
        "auth_http::tests::formal_replay::all_epoch_changes_close_both_sockets",
        "world_room::tests::formal_replay::pins_survive_activation_and_recovery",
        "world_room::tests::formal_replay::stale_request_cannot_write_after_driver_fence",
        "auth_http::tests::accounts::logout_between_verification_and_character_save_prevents_the_write",
        "world_room::driver::tests::fenced_admission_denies_inflight_upgrades_and_never_revokes_fresh_sessions",
        "world_room::driver::tests::epoch::epoch_model_traces_replay_against_the_real_actor_and_sqlite_writer",
        "world_room::driver::tests::a_lagging_driver_reconciles_every_owner_before_dispatch_and_loses_no_followup_fence",
        "world_ws::tests::overflow_rechecks_committed_epochs_and_keeps_listening_for_the_next_logout",
        "content_reload::tests::manual_activation_reports_busy_invalid_and_unavailable_without_swapping",
        "room::tests::combat_retry_enemy_phase_and_reset",
        "world_room::tests::settlement::journal_traces_replay_against_both_writer_paths_with_real_database_reopens",
        "world_room::tests::mainland::real_crypt_first_clear_and_resonant_chest_at_the_gate",
        "world_room::tests::resume::previous_nave_reopens_on_the_same_tile_and_preserves_paid_admission",
        "world_room::tests::resume::old_cells_are_checked_before_projection_to_the_wider_floor",
        "world_room::tests::resume::a_mutable_floor_save_can_neither_cross_a_locked_door_nor_overwrite_a_command",
    ]
    check_cases([test], cases, env)
    # The process fixtures use private loopback ports and disposable databases.
    check_cases(["cargo", "test", "--locked", "-p", "server-zone", "--test", "backend", "--"], [
        "production_logout_closes_joined_and_prejoin_sockets_and_fences_http",
        "upgrade_and_password_change_revoke_live_sessions_without_losing_the_character",
        "privy::signed_launcher_profile_upgrades_live_guest_and_links_all_six_providers",
        "content::dev_reload_updates_all_public_projections_while_invalid_edits_keep_the_old_snapshot",
        "content::active_battle_pins_content_across_reload_and_restart_and_next_placement_advances",
    ])


def check_cases(command, cases, env=None):
    completed = subprocess.run([*command, "--exact", *cases], env=env, stdout=subprocess.PIPE, text=True)
    print(completed.stdout, end="")
    completed.check_returncode()
    for case in cases:
        if f"test {case} ... ok" not in completed.stdout.splitlines():
            raise SystemExit(f"Missing replay result for {case}")


with tempfile.TemporaryDirectory(prefix="solvane-zone-replay-") as directory:
    run(Path(directory))
