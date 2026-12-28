import Foundation
import KaleidoBoard
import KaleidoPorts
import Testing

@testable import Kaleido
@testable import KaleidoCore

@Test func onlyWhatChangedIsDrawnAgain() {
    var old = WidgetBoard()
    #expect(old.changes(from: nil) == Set(WidgetName.allCases))
    var new = old
    new.countdown = .paused(seconds: 60)
    #expect(new.changes(from: old) == [.focus])
    #expect(new.changes(from: new).isEmpty)
    old = new
    new.tint = [0, 0, 1]
    #expect(new.changes(from: old) == Set(WidgetName.allCases))
}

@Test func theBoardIsKeptWhereOnlyTheUserCanReadIt() throws {
    let folder = URL.temporaryDirectory.appending(path: "kaleido-board-\(UUID().uuidString)")
    defer { try? FileManager.default.removeItem(at: folder) }
    let file = BoardFile(url: folder.appending(path: "board.json"))
    #expect(file.read() == nil)
    var board = WidgetBoard()
    board.day = [.init(title: "Dentist", starts: .init(timeIntervalSince1970: 100), ends: nil)]
    board.week = [.init(date: .init(timeIntervalSince1970: 0), leaves: [.sun, nil, nil, nil], count: 1, isAhead: false, isToday: true)]
    try file.write(board)
    #expect(file.read() == board)
    let mode = try FileManager.default.attributesOfItem(atPath: file.url.path)[.posixPermissions] as? Int
    #expect(mode == 0o600)
    try file.remove()
    #expect(file.read() == nil)
    try file.remove()
}

@Test func everyWidgetOfTheAssistantIsInTheGallery() {
    for kind in [WidgetKind.clock, .day, .music, .focus, .load, .week, .weather] { #expect(WidgetName(rawValue: "\(kind)") != nil) }
}
