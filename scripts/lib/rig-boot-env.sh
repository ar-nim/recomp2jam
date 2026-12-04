#!/usr/bin/env bash
# One clean-env entry point for driver shells that boot through rig-run.sh.
#
# The owner's Wayland session variables once put a rig client on the real
# desktop, and rig-run.sh still refuses them before boot. A driver must strip
# them at its own boot seam so a wave does not waste an attempt. This helper
# is that seam; the refusal in rig-run.sh stays as the fail-loud backstop.

# Every variable that can bind a booted client to the owner's session.
RIG_BOOT_ENV_STRIPPED_VARS=(
  WAYLAND_DISPLAY
  XDG_SESSION_TYPE
  QT_QPA_PLATFORM
  WAYLAND_SOCKET
)

# Run a boot command in the clean environment. Drivers use `exec` on this
# file when timeout(1) or another external launcher needs a command.
rig_boot_command() {
  local -a scrub=()
  local variable
  for variable in "${RIG_BOOT_ENV_STRIPPED_VARS[@]}"; do
    scrub+=(-u "$variable")
  done
  env "${scrub[@]}" "$@"
}

# Keep a driver's own process clean as well, for phases that run after boot.
rig_boot_env_sanitize_current() {
  local variable
  for variable in "${RIG_BOOT_ENV_STRIPPED_VARS[@]}"; do
    unset "$variable"
  done
}

# The seam a guard probes: print the environment the boot child inherits.
rig_boot_env_probe() {
  rig_boot_command env
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
  case "${1:-}" in
    exec)
      shift
      rig_boot_command "$@"
      ;;
    probe)
      rig_boot_env_probe
      ;;
    *)
      echo "usage: rig-boot-env.sh {exec <command> [args...] | probe}" >&2
      exit 2
      ;;
  esac
fi
