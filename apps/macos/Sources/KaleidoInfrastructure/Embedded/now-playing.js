ObjC.import('Foundation');

/**
 * Talks to the system's "Now Playing" service from osascript, which macOS lets read it.
 * Without arguments it prints one JSON line per change; `send <command> [seconds]` controls playback.
 * @param {string[]} argv
 */
function run(argv) {
    $.NSBundle.bundleWithPath('/System/Library/PrivateFrameworks/MediaRemote.framework/').load;
    if (argv[0] === 'send') return send(argv[1], Number(argv[2]));
    watch();
}

/** @param {string} command @param {number} seconds */
function send(command, seconds) {
    if (command === 'seek') {
        ObjC.bindFunction('MRMediaRemoteSetElapsedTime', ['void', ['double']]);
        $.MRMediaRemoteSetElapsedTime(seconds);
    } else {
        ObjC.bindFunction('MRMediaRemoteSendCommand', ['bool', ['int', 'id']]);
        const codes = { play: 0, pause: 1, next: 4, previous: 5 };
        if (!$.MRMediaRemoteSendCommand(codes[command], $())) throw new Error('refused');
    }
    // The request travels asynchronously; exiting at once would drop it.
    wait(0.2);
}

/** Prints changes until the app that started this process is gone. */
function watch() {
    ObjC.bindFunction('getppid', ['int', []]);
    const request = $.NSClassFromString('MRNowPlayingRequest');
    let last = '';
    while ($.getppid() !== 1) {
        const line = JSON.stringify(read(request));
        if (line !== last) {
            $.NSFileHandle.fileHandleWithStandardOutput.writeData($(line + '\n').dataUsingEncoding($.NSUTF8StringEncoding));
            last = line;
        }
        wait(1);
    }
}

/** @returns {object | null} */
function read(request) {
    const item = request.localNowPlayingItem;
    if (item.isNil()) return null;
    const info = item.nowPlayingInfo;
    if (info.isNil()) return null;
    const value = key => ObjC.deepUnwrap(info.objectForKey('kMRMediaRemoteNowPlayingInfo' + key));
    const client = request.localNowPlayingPlayerPath.client;
    const measured = value('Timestamp');
    return {
        // Safari plays through a helper process; its parent is the app people know.
        app: ObjC.unwrap(client.parentApplicationBundleIdentifier) || ObjC.unwrap(client.bundleIdentifier) || '',
        title: value('Title') || '',
        artist: value('Artist') || '',
        isPlaying: Boolean(request.localIsPlaying),
        duration: value('Duration') || 0,
        position: value('ElapsedTime') || 0,
        measuredAt: measured ? measured.getTime() / 1000 : null,
    };
}

/** @param {number} seconds */
function wait(seconds) {
    $.NSRunLoop.currentRunLoop.runUntilDate($.NSDate.dateWithTimeIntervalSinceNow(seconds));
}
