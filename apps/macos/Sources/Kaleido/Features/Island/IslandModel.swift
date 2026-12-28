import KaleidoCore
import SwiftUI

/// Shape and page of the island.
@Observable
final class IslandModel {
    /// False until the welcome is complete; the island then slides in from the edge.
    var isPresent = false
    /// True while the island is open.
    var isExpanded = false
    /// True while open by itself, until the user takes part.
    var isPassive = false
    /// True while the pointer is over the island.
    var isHovering = false
    /// Grows each time the island swallows something sent to it.
    var catches = 0
    /// Direction the mark leans towards.
    var gaze = CGSize.zero
    /// Width of the camera housing, zero on displays without one.
    var notchWidth: CGFloat = 0
    /// Height of the menu bar.
    var barHeight: CGFloat = 30
    /// True while the news covers the top of the page.
    var showsNews = false
    /// Settings page to open; the view clears it.
    var requestedSettings: SettingsPage?
    /// Page on screen.
    private(set) var tab = IslandTab.assistant
    /// True when the last page change moved to a later page.
    private(set) var movesForward = true

    /// Goes to a page and remembers the direction for its transition.
    func show(_ next: IslandTab) {
        let order = allPages()
        movesForward = (order.firstIndex(of: next) ?? 0) >= (order.firstIndex(of: tab) ?? 0)
        if next != tab { showsNews = false }
        tab = next
    }
}
