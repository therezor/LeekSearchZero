#!/bin/sh
# Stand-in for curl in tests and mockups: ignores its args and prints a canned
# ProxyNova response. Covers a plain pair, a password with a colon, and an
# empty password. Point LEEK_CURL at this file.
printf '%s\n' '{"count": 42, "lines": ["admin@example.com:hunter2", "bob@example.com:p4ss:word", "carol@example.com:"]}'
