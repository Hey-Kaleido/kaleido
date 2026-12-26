#!/bin/sh
if cat | grep -q '@/'; then found=leaked; else found=safe; fi
printf '{"is_error":false,"result":"%s"}\n' "$found"
