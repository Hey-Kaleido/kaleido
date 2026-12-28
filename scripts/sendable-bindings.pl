#!/usr/bin/env perl -0pi
# Brings to the Swift of UniFFI 0.32 the Sendable marks of 0.33, which Swift 6 needs. Delete it when C# supports 0.33.
use strict;
use warnings;

s/^private func uniffiTraitInterfaceCallAsync.*?^\) \{/$& =~ s{\@escaping \(}{\@escaping \@Sendable (}gr/gmse;
s/^public func (\w+_lower\()/\@Sendable public func $1/gm;
s/let makeCall = \{(\s+)\(\) async/let makeCall = {$1\@Sendable () async/g;
s/let uniffiHandleSuccess = \{ \(/let uniffiHandleSuccess = { \@Sendable (/g;
s/let uniffiHandleError = \{ \(statusCode, errorBuf\)/let uniffiHandleError = { \@Sendable (statusCode: Int8, errorBuf: RustBuffer)/g;

# Rust hands each buffer over to a single call, as the generator of 0.33 also states.
s{(\{ \(\n((?:\s+\w+: [^\n]+\n)+)\s+\) in\n)(\s+)(let makeCall)}{
    my ($head, $arguments, $indent, $call) = ($1, $2, $3, $4);
    my @buffers = $arguments =~ /(\w+): RustBuffer,?\n/g;
    $head . join('', map { "${indent}nonisolated(unsafe) let $_ = $_\n" } @buffers) . $indent . $call
}ge;
