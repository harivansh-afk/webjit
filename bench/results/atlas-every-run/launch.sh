#!/bin/sh
export WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000
export CHROME_DEVEL_SANDBOX=/nix/store/ixq7i1nsixqbjv4j94nyn3mcpa6vrc7f-chromium-149.0.7827.114-sandbox/bin/__chromium-suid-sandbox
exec /home/rathi/chromium-build/src/out/Release/chrome \
  --user-data-dir=/tmp/bdu-atlas-every-run/profile --remote-debugging-port=19234 --enable-agent-protocol \
  --ozone-platform=wayland --disable-gpu-compositing --no-first-run --no-default-browser-check \
  --disable-background-timer-throttling --disable-renderer-backgrounding --disable-backgrounding-occluded-windows \
  --window-position=-5000,-5000 --window-size=1280,900 about:blank
