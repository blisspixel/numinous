#!/usr/bin/env bash
# Install the Linux headers the App and CLI audio and input stacks need.
#
# Third-party apt sources shipped on runner images (Google Chrome, Microsoft prod)
# can fail apt-get update with hash mismatches or HTTP 403 and break otherwise
# green jobs. Drop them before updating Ubuntu package lists.
set -euo pipefail
sudo rm -f \
  /etc/apt/sources.list.d/google-chrome.list \
  /etc/apt/sources.list.d/google-chrome.sources \
  /etc/apt/sources.list.d/google.list \
  /etc/apt/sources.list.d/microsoft-prod.list \
  /etc/apt/sources.list.d/microsoft-prod.sources
sudo apt-get update
sudo apt-get install -y "$@"
