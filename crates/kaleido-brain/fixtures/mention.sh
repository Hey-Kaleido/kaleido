#!/bin/sh
input=$(cat | tr '\n' ' ')
echo Welcome
printf '{"is_error":false,"result":"%s"}\n' "$input"
