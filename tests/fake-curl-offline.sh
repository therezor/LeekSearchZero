#!/bin/sh
# Stand-in for curl that fails as if the network is down: exit 7 is curl's
# "couldn't connect". LeekSearch maps it to Offline.
exit 7
