#!/usr/bin/env bash
# Usage: ./vergleich.sh <count> <max s>: three gossip settings side by side, B joins late.
cd "$(dirname "$0")"; O=/tmp/claude-1001/s/797929992656/scratchpad
./messen.sh transfer $1 4000000 late $2 > $O/g-werk.txt 2>&1 &
SCHNELL=1 ./messen.sh transfer $1 4000000 late $2 > $O/g-schnell.txt 2>&1 &
GOSSIP='{"initiateIntervalMs":10000,"initiateJitterMs":1000,"minInitiateIntervalMs":10000}' ./messen.sh transfer $1 4000000 late $2 > $O/g-10s.txt 2>&1 &
wait
