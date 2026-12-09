#!/bin/bash
# The optional Bluetooth adapter's decisions in the app: each link's LED timing and when the
# adapter is taken or let go (SenseLink.swift).
set -euo pipefail
repo_dir="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$repo_dir/build/tests" "$repo_dir/build/ModuleCache"
xcrun swiftc -swift-version 6 -parse-as-library -module-cache-path "$repo_dir/build/ModuleCache" \
    "$repo_dir/app/Sources/Halliday/SenseLink.swift" \
    "$repo_dir/tools/tests/SenseLinkTests.swift" \
    -o "$repo_dir/build/tests/sense-link-tests"
"$repo_dir/build/tests/sense-link-tests"

# The companion's Controllers section really shows what was tested above, and the README says
# the same of the adapter: optional, the recommended one, the chip to buy.
need() { grep -qF -- "$2" "$repo_dir/$1" || { echo "FAIL: $1 lacks: $2"; exit 1; }; }
for text in 'SenseAdapterGuide.whatItIs' 'SenseAdapterGuide.whatToBuy' 'SenseAdapterGuide.pairingSteps' \
    'SenseAdapterGuide.backToTheMac' 'adapter.recognized' 'adapter.advice' 'model.onAdapterLook?()' 'case .controllers: ControllersPane(model: model)'; do
    need app/Sources/Halliday/CompanionWindow.swift "$text"
done
need app/Sources/Halliday/SenseControllers.swift 'SenseAdapter.look()'
need app/Sources/Halliday/SenseControllers.swift 'adapter: USB shows '
need app/Sources/Halliday/SenseControllers.swift 'func lookForAdapterNow()'
for text in "You don't need one." 'TP-Link UB500' 'RTL8761B' 'RTL8761BU' 'Controllers'; do need README.md "$text"; done
echo "sense link: the companion and the README say it"
