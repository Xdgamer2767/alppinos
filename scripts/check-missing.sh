#!/bin/bash
# Check packages (passed as args) exist in apt; print MISSING ones
for p in "$@"; do
  n=$(apt-cache policy "$p" 2>/dev/null | wc -l)
  if [ "$n" -eq 0 ]; then
    echo "MISSING: $p"
  else
    echo "OK: $p"
  fi
done
