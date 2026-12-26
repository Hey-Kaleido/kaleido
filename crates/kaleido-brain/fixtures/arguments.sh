#!/bin/sh
cat > /dev/null
printf '{"is_error":false,"result":"%s"}\n' "$(echo "$*" | tr -d '"')"
