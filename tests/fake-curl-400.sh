#!/bin/sh
# Stand-in for curl: ProxyNova rejecting a query. Body then the status line,
# as `-w "\\n%{http_code}"` produces.
printf '%s\n%s' '{"error": "query too short"}' '400'
