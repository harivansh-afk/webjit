#!/bin/sh
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
exec /nix/store/xbxz077kh6zk5hkxi0qalnba3b2bv8zv-chromium-149.0.7827.114/bin/chromium \
  --user-data-dir=/tmp/bdu-warm-first/profile --remote-debugging-port=19232 --enable-agent-protocol \
  --ozone-platform=wayland --disable-gpu-compositing --no-first-run --no-default-browser-check \
  --disable-background-timer-throttling --disable-renderer-backgrounding --disable-backgrounding-occluded-windows \
  --window-position=-5000,-5000 --window-size=1280,900 about:blank
