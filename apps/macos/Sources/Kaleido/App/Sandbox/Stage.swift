#if DEBUG
    import AppKit
    import KaleidoCore
    import SwiftUI

    /// Plays product scenarios over staged wallpapers and captures them: `Kaleido --stage <output> <wallpapers> [scenario…]`.
    @MainActor
    struct Stage {
        /// Part of the screen that is staged and captured, in points.
        static let size = CGSize(width: 1440, height: 900)
        private let model: AppModel
        private let controller: IslandController
        private let output: URL
        private let backdrop: Backdrop

        /// Returns false when the flag is absent.
        static func runIfRequested(model: AppModel, controller: IslandController) -> Bool {
            let arguments = ProcessInfo.processInfo.arguments
            guard let flag = arguments.firstIndex(of: "--stage"), arguments.indices.contains(flag + 2) else { return false }
            let wanted = arguments.dropFirst(flag + 3).prefix { !$0.hasPrefix("-") }
            let stage = Stage(
                model: model, controller: controller, output: URL(filePath: arguments[flag + 1]),
                backdrop: Backdrop(wallpapers: URL(filePath: arguments[flag + 2])))
            Task {
                controller.show()
                await stage.wait(2)
                for scenario in Scenario.allCases where wanted.isEmpty || wanted.contains(scenario.rawValue) {
                    await stage.reset(scenario.wallpaper)
                    await stage.play(scenario)
                }
                NSApp.terminate(nil)
            }
            return true
        }

        private func play(_ scenario: Scenario) async {
            switch scenario {
            case .playing:
                Sandbox.player.set(playing: true)
                await wait(2)
                await still(scenario)
            case .music:
                Sandbox.player.set(playing: true)
                await open(.music)
                await still(scenario)
            case .library:
                Sandbox.player.set(playing: true)
                model.library.isOpen = true
                await open(.music)
                await still(scenario)
                model.library.query = Sandbox.say("garden", "jardín")
                await wait(1)
                await still(scenario, "search")
                model.library.query = ""
                model.library.isOpen = false
            case .day:
                await open(.day)
                await still(scenario)
            case .focus:
                model.timer.start(minutes: 25)
                await open(.day)
                await still(scenario)
            case .voice:
                await film(scenario, seconds: 11) {
                    await wait(1.2)
                    controller.talk()
                    await wait(1.5)
                    await still(scenario)
                    await wait(1.9)
                    model.assistant.release()
                    await wait(2)
                    await still(scenario, "proposal")
                    await wait(1)
                    await model.assistant.confirm()
                    await wait(1.8)
                    controller.isPinned = false
                    controller.collapse()
                }
            case .answer:
                model.assistant.input = Sandbox.say("What is 15% of 340?", "¿Cuánto es 15% de 340?")
                await open(.assistant)
                await model.assistant.submit()
                await wait(1)
                await still(scenario)
            case .agents:
                await film(scenario, seconds: 11) {
                    report(.begin)
                    await wait(2)
                    report(.ask)
                    await wait(2.6)
                    await still(scenario)
                    if let ask = model.agents.asks.first { model.agents.decide(ask, .allow) }
                    await wait(1.4)
                    await still(scenario, "sessions")
                    controller.collapse()
                    await wait(1)
                    report(.finish)
                    await wait(1.4)
                    await still(scenario, "finished")
                }
            case .tour:
                Sandbox.player.set(playing: true)
                await film(scenario, seconds: 11) {
                    await wait(1.2)
                    model.timer.start(minutes: 25)
                    model.island.show(.day)
                    controller.expand(takingFocus: false)
                    for tab in [IslandTab.music, .mac, .assistant] {
                        await wait(2)
                        model.island.show(tab)
                    }
                    await wait(1.6)
                    controller.collapse()
                }
            case .drop:
                await film(scenario, seconds: 8) {
                    await wait(1)
                    model.shelf.reach = -150
                    model.shelf.isTargeted = true
                    for step in 0...40 {
                        model.shelf.reach = -150 + CGFloat(step) * 5
                        await wait(0.04)
                    }
                    await still(scenario, "near")
                    model.shelf.isTargeted = false
                    model.island.catches += 1
                    model.shelf.add([URL(filePath: "/System/Applications/Calendar.app")])
                    await wait(2.5)
                    model.shelf.clear()
                    controller.collapse()
                }
            case .settings:
                await DebugSnapshot.showSettings { window, page in
                    let screen = NSScreen.screens.first?.frame ?? .zero
                    window.setFrameOrigin(
                        NSPoint(x: screen.midX - window.frame.width / 2, y: screen.maxY - (Self.size.height + window.frame.height) / 2 - 20))
                    window.level = .init(rawValue: NSWindow.Level.mainMenu.rawValue + 2)
                    // An inactive window draws its controls in gray.
                    NSApp.activate(ignoringOtherApps: true)
                    window.makeKeyAndOrderFront(nil)
                    // The open window follows the system when it changes, so both looks come from the same one.
                    for (name, look) in [("", NSAppearance.Name.aqua), ("-dark", .darkAqua)] {
                        NSApp.appearance = NSAppearance(named: look)
                        await wait(0.8)
                        await still(scenario, page + name)
                    }
                    NSApp.deactivate()
                    await wait(0.8)
                    await still(scenario, page + "-inactive")
                }
                NSApp.appearance = nil
            }
        }

        private func reset(_ wallpaper: String) async {
            controller.isPinned = false
            model.assistant.cancel()
            model.timer.stop()
            Sandbox.player.set(playing: false)
            controller.collapse()
            backdrop.show(wallpaper, barHeight: model.island.barHeight)
            await wait(1.2)
        }

        private func open(_ tab: IslandTab) async {
            model.island.show(tab)
            controller.expand(takingFocus: false)
            controller.isPinned = true
            await wait(1.4)
        }

        private func wait(_ seconds: Double) async { try? await Task.sleep(for: .seconds(seconds)) }

        private func still(_ scenario: Scenario, _ detail: String = "") async {
            await capture(scenario.rawValue + (detail.isEmpty ? "" : "-" + detail) + ".png", ["-x"])
        }

        private func film(_ scenario: Scenario, seconds: Int, _ action: () async -> Void) async {
            async let recording: Void = capture(scenario.rawValue + ".mov", ["-x", "-v", "-V\(seconds)"])
            await action()
            await recording
        }

        private func capture(_ name: String, _ options: [String]) async {
            let area = [backdrop.origin.x, 0, Self.size.width, Self.size.height].map { String(Int($0)) }.joined(separator: ",")
            let process = Process(), file = output.appending(path: name)
            // A film never replaces an existing one.
            try? FileManager.default.removeItem(at: file)
            process.executableURL = URL(filePath: "/usr/sbin/screencapture")
            process.arguments = options + ["-R\(area)", file.path]
            try? process.run()
            while process.isRunning { await wait(0.05) }
        }

        private enum Report { case begin, ask, finish }

        /// Talks to the app through the real hook, as an agent would.
        private func report(_ moment: Report) {
            let store = Sandbox.say("store", "tienda"), site = Sandbox.say("blog", "bitacora")
            let command = #""tool_name":"Bash","tool_input":{"command":"npm run build && npm test"}"#
            switch moment {
            case .begin:
                hook("claude", "stage-1", store, "UserPromptSubmit")
                hook("codex", "stage-2", site, "UserPromptSubmit")
            case .ask: hook("claude", "stage-1", store, "PermissionRequest", command)
            case .finish: hook("claude", "stage-1", store, "Stop")
            }
        }

        private func hook(_ agent: String, _ session: String, _ project: String, _ event: String, _ more: String = #""tool_name":"""#) {
            let process = Process(), input = Pipe()
            process.executableURL = Bundle.main.bundleURL.appending(path: "Contents/Helpers/kaleido-hook")
            process.arguments = [agent]
            process.standardInput = input
            process.standardOutput = FileHandle.nullDevice
            try? process.run()
            let payload = #"{"session_id":"\#(session)","cwd":"/work/\#(project)","hook_event_name":"\#(event)",\#(more)}"#
            input.fileHandleForWriting.write(Data(payload.utf8))
            try? input.fileHandleForWriting.close()
        }
    }

    /// What can be staged, in capture order.
    private enum Scenario: String, CaseIterable {
        case playing, music, library, day, focus, voice, answer, tour, drop, agents, settings

        var wallpaper: String {
            switch self {
            case .playing, .voice: "petals-dawn"
            case .music, .library, .agents: "petals-night"
            case .day, .settings: "patio"
            case .focus: "agave"
            case .answer: "fern"
            case .tour, .drop: "agave"
            }
        }
    }

    /// A pretend desktop that covers the middle of the screen. The user's own wallpaper is never changed.
    private final class Backdrop {
        /// Corner of the staged area in screen coordinates.
        let origin: CGPoint
        private let window: NSWindow
        private let wallpapers: URL

        /// Prepares the window without showing it.
        init(wallpapers: URL) {
            self.wallpapers = wallpapers
            let screen = NSScreen.screens.first?.frame ?? .zero
            origin = CGPoint(x: (screen.midX - Stage.size.width / 2).rounded(), y: screen.maxY - Stage.size.height)
            window = NSWindow(contentRect: NSRect(origin: origin, size: Stage.size), styleMask: .borderless, backing: .buffered, defer: false)
            window.isReleasedWhenClosed = false
            window.level = .init(rawValue: NSWindow.Level.mainMenu.rawValue + 1)
            window.collectionBehavior = [.canJoinAllSpaces, .stationary, .ignoresCycle]
        }

        /// Changes the wallpaper.
        func show(_ name: String, barHeight: CGFloat) {
            let image = NSImage(contentsOf: wallpapers.appending(path: "\(name).jpg"))
            window.contentView = NSHostingView(rootView: Desktop(wallpaper: image, barHeight: barHeight))
            window.orderFrontRegardless()
        }
    }

    private struct Desktop: View {
        let wallpaper: NSImage?
        let barHeight: CGFloat

        var body: some View {
            ZStack(alignment: .top) {
                if let wallpaper {
                    Image(nsImage: wallpaper).resizable().scaledToFill().frame(width: Stage.size.width, height: Stage.size.height).clipped()
                }
                HStack(spacing: 20) {
                    Text(verbatim: Sandbox.say("Notes", "Notas")).bold()
                    ForEach(menus, id: \.self) { Text(verbatim: $0) }
                    Spacer()
                    Image(systemName: "wifi")
                    Image(systemName: "battery.100percent")
                    Text(verbatim: Date.now.formatted(.dateTime.weekday(.abbreviated).day().month(.abbreviated).hour().minute()))
                }
                .font(.system(size: 13, weight: .medium))
                .foregroundStyle(.white)
                .shadow(color: .black.opacity(0.35), radius: 3)
                .padding(.horizontal, 20)
                .frame(height: barHeight)
            }
            .frame(width: Stage.size.width, height: Stage.size.height)
        }

        private var menus: [String] {
            Sandbox.isSpanish ? ["Archivo", "Edición", "Formato", "Visualización"] : ["File", "Edit", "Format", "View"]
        }
    }
#endif
