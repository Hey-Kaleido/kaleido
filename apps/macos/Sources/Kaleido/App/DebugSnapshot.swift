#if DEBUG
    import AppKit
    import SwiftUI
    import KaleidoCore
    import KaleidoPorts

    /// Renders every screen to PNG without Screen Recording: `Kaleido --snapshots <folder>`, or only a part with a last `settings` or `greeting`.
    enum DebugSnapshot {
        /// Returns false when the flag is absent.
        static func runIfRequested(model: AppModel, controller: IslandController) -> Bool {
            let arguments = ProcessInfo.processInfo.arguments
            guard let flag = arguments.firstIndex(of: "--snapshots"), arguments.indices.contains(flag + 1) else { return false }
            let folder = URL(filePath: arguments[flag + 1])
            if arguments.last == "settings" {
                Task {
                    await captureSettings(model, folder)
                    NSApp.terminate(nil)
                }
                return true
            }
            if arguments.last == "greeting" {
                Task {
                    await captureGreeting(folder)
                    NSApp.terminate(nil)
                }
                return true
            }
            controller.show()
            Task {
                try? await Task.sleep(for: .seconds(3.5))
                save(controller.contentView, folder, "00-collapsed")
                model.notices.post(
                    .agentFinished, source: "sample", subject: "Refactor the whole settings window and every test that touches it")
                try? await Task.sleep(for: .seconds(0.8))
                save(controller.contentView, folder, "01-long-name")
                [.todo, .focus, .agent, .meeting, .todo].forEach(model.week.record)
                controller.isPinned = true
                for (index, tab) in allPages().enumerated() {
                    model.island.show(tab)
                    controller.expand(takingFocus: false)
                    try? await Task.sleep(for: .seconds(1))
                    save(controller.contentView, folder, "1\(index)-\(tab)")
                }
                model.timer.start(minutes: 25)
                model.island.show(.day)
                controller.expand(takingFocus: false)
                try? await Task.sleep(for: .seconds(1.2))
                save(controller.contentView, folder, "20-timer")
                model.island.show(.assistant)
                model.assistant.input = "Agenda junta con Ana el lunes a las 4 por media hora"
                try? await Task.sleep(for: .seconds(0.3))
                await model.assistant.submit()
                controller.expand(takingFocus: false)
                try? await Task.sleep(for: .seconds(1))
                save(controller.contentView, folder, "21-confirm")
                model.assistant.cancel()
                await captureAssistant(model, controller, folder)
                await captureDesktop(model, folder)
                await captureSettings(model, folder)
                await captureAsk(model, controller, folder)
                await captureGreeting(folder)
                for page in OnboardingPage.allCases {
                    let window = offstage(OnboardingView(model: model, page: page, finish: {}), width: 640, height: 560)
                    try? await Task.sleep(for: .seconds(1.6))
                    if let view = window.contentView { save(view, folder, "3\(page.rawValue)-onboarding") }
                    window.close()
                }
                NSApp.terminate(nil)
            }
            return true
        }

        /// The greeting while it is written and when it ends.
        private static func captureGreeting(_ folder: URL) async {
            let window = offstage(GreetingView {}, width: 1440, height: 900)
            for (name, delay) in [("29-greeting", 2.2), ("30-greeting", 3.5)] {
                try? await Task.sleep(for: .seconds(delay))
                if let view = window.contentView { save(view, folder, name) }
            }
            window.close()
        }

        private static func offstage(_ view: some View, width: CGFloat, height: CGFloat) -> NSWindow {
            let window = NSWindow(
                contentRect: NSRect(x: -4000, y: 0, width: width, height: height), styleMask: .borderless, backing: .buffered, defer: false)
            window.isReleasedWhenClosed = false
            window.contentView = NSHostingView(rootView: view)
            window.orderBack(nil)
            return window
        }

        /// Voice, answers and cards. `KALEIDO_SAMPLE_SERVER` is the address of a local model, or `claude-code`.
        private static func captureAssistant(_ model: AppModel, _ controller: IslandController, _ folder: URL) async {
            let assistant = model.assistant
            func shoot(_ name: String, after delay: Double = 1) async {
                controller.expand(takingFocus: false)
                model.island.show(.assistant)
                try? await Task.sleep(for: .seconds(delay))
                save(controller.contentView, folder, name)
            }
            model.brain.settings.provider = .off
            assistant.input = "¿Por qué el cielo es azul?"
            await assistant.submit()
            await shoot("40-unanswered")
            for (name, request) in [
                ("41-help", "ayuda"), ("42-files", "busca el archivo README"), ("43-calculator", "cuánto es 15% de 340"), ("43-clips", "qué copié"),
                ("43-weather", "qué clima hace"),
            ] {
                assistant.cancel()
                assistant.input = request
                await assistant.submit()
                await shoot(name)
            }
            assistant.cancel()
            for (name, answer) in drawings {
                assistant.pretend(answer: answer)
                await shoot(name)
                assistant.cancel()
            }
            model.calls.pretend(Call(channelId: "1", channel: "Lounge", isMuted: true, isDeafened: false))
            model.shelf.add([URL(filePath: "/System/Applications/Calendar.app"), URL(filePath: "/etc/hosts")])
            await shoot("49-call-and-shelf")
            Sandbox.downloads.isBusy = true
            await shoot("49-downloads", after: 2)
            model.shelf.clear()
            controller.isPinned = false
            controller.collapse()
            try? await Task.sleep(for: .seconds(1.2))
            save(controller.contentView, folder, "49-call-closed")
            Sandbox.downloads.isBusy = false
            controller.isPinned = true
            model.calls.pretend(nil)
            await captureOnAir(model, controller, folder)
            guard let server = ProcessInfo.processInfo.environment["KALEIDO_SAMPLE_SERVER"] else { return }
            let provider = server == "claude-code" ? BrainProvider.claudeCode : .compatible
            model.brain.settings = BrainSettings(
                provider: provider, claudeModel: "claude-opus-5-6", address: server, compatibleModel: "sample")
            assistant.cancel()
            controller.isPinned = false
            controller.talk()
            func shootVoice(_ name: String, after delay: Double) async {
                try? await Task.sleep(for: .seconds(delay))
                save(controller.voiceView, folder, name)
            }
            await shootVoice("44-listening", after: 0.8)
            await shootVoice("45-listening-words", after: 1.6)
            assistant.release()
            for (index, delay) in [0.12, 0.1, 0.12, 0.1].enumerated() { await shootVoice("46-flight-\(index)", after: delay) }
            try? await Task.sleep(for: .seconds(0.6))
            save(controller.contentView, folder, "47-thinking")
            for _ in 0..<60 where assistant.answer == nil { try? await Task.sleep(for: .seconds(0.25)) }
            controller.isPinned = true
            try? await Task.sleep(for: .seconds(1))
            save(controller.contentView, folder, "48-answer")
            assistant.cancel()
        }

        /// One answer of each shape.
        private static let drawings = [
            (
                "43-drawn-steps",
                "Para un café de prensa:\n1. Calienta el agua a **93 °C**.\n2. Pon 15 g de café molido grueso.\n3. Vierte el agua y espera cuatro minutos.\n4. Baja el émbolo despacio.\n```choices\nPonme un timer de 4 minutos\n¿Qué molienda uso?\n```"
            ),
            (
                "43-drawn-table",
                "Marte es el más parecido en duración del día.\n| Planeta | Día | Lunas |\n|---|---|---|\n| Tierra | 24 h | 1 |\n| Marte | 24.6 h | 2 |\n| Júpiter | 9.9 h | 95 |"
            ),
            (
                "43-drawn-bars",
                "El Nilo y el Amazonas son los más largos.\n```bars\nNilo | 6650 km\nAmazonas | 6400 km\nYangtsé | 6300 km\nDanubio | 2850 km\n```"
            ),
        ]

        /// Recordings, live streams and the words of a song.
        private static func captureOnAir(_ model: AppModel, _ controller: IslandController, _ folder: URL) async {
            _ = await model.recording.start()
            model.studio.pretend(Studio(isRecording: false, isLive: true))
            controller.expand(takingFocus: false)
            model.island.show(.assistant)
            try? await Task.sleep(for: .seconds(2))
            save(controller.contentView, folder, "49-on-air")
            controller.isPinned = false
            controller.collapse()
            try? await Task.sleep(for: .seconds(1.2))
            save(controller.contentView, folder, "49-on-air-closed")
            controller.isPinned = true
            model.studio.pretend(Studio(isRecording: false, isLive: false))
            await model.recording.stop()
            model.shelf.clear()
            model.lyrics.isOpen = true
            Sandbox.player.set(playing: true)
            controller.expand(takingFocus: false)
            model.island.show(.music)
            try? await Task.sleep(for: .seconds(3))
            save(controller.contentView, folder, "49-lyrics")
            model.lyrics.isOpen = false
            model.mixer.isOpen = true
            if model.mixer.apps.count > 2 {
                await model.mixer.set(40, for: model.mixer.apps[0])
                await model.mixer.set(0, for: model.mixer.apps[2])
            }
            try? await Task.sleep(for: .seconds(1.5))
            save(controller.contentView, folder, "49-mixer")
            model.mixer.isOpen = false
            Sandbox.player.set(playing: false)
            model.studio.pretend(Studio(isRecording: false, isLive: true))
            model.island.show(.assistant)
            for theme in allThemes() {
                model.presence.settings.theme = theme
                try? await Task.sleep(for: .seconds(1.6))
                save(controller.contentView, folder, "49-chat-\(theme)")
            }
            model.presence.settings.theme = .black
            model.studio.pretend(Studio(isRecording: false, isLive: false))
            _ = model.chat.show(false)
        }

        private static func captureSettings(_ model: AppModel, _ folder: URL) async {
            model.presence.settings.workHoursEnabled = true
            await showSettings { window, page in
                window.level = .floating
                await shoot(window, folder, "5-settings-\(page)")
            }
        }

        /// Every widget, and the moving wallpaper.
        private static func captureDesktop(_ model: AppModel, _ folder: URL) async {
            let desktop = DesktopController(model: model)
            for kind in allWidgets() { model.desktop.set(kind, on: true) }
            model.desktop.wallpaper = .lights
            desktop.sync()
            try? await Task.sleep(for: .seconds(4))
            for (name, view) in desktop.contentViews { save(view, folder, "40-\(name)") }
            for kind in allWidgets() { model.desktop.set(kind, on: false) }
            model.desktop.wallpaper = .system
            desktop.sync()
            let town = model.weather.town
            for (name, next) in [("chosen", town), ("empty", nil)] {
                model.weather.town = next
                let window = offstage(Form { WeatherSettingsView(model: model.weather) }.formStyle(.grouped), width: 480, height: 260)
                try? await Task.sleep(for: .seconds(1))
                if let view = window.contentView { save(view, folder, "40-weather-\(name)") }
                window.close()
            }
            model.weather.town = town
        }

        /// Opens the real settings window and visits each page.
        static func showSettings(_ visit: (NSWindow, String) async -> Void) async {
            let saved = UserDefaults.standard.string(forKey: SettingsPage.key)
            defer { UserDefaults.standard.set(saved, forKey: SettingsPage.key) }
            let opener = NSWindow(contentRect: .zero, styleMask: .borderless, backing: .buffered, defer: false)
            opener.isReleasedWhenClosed = false
            opener.contentView = NSHostingView(rootView: SettingsOpener())
            opener.orderBack(nil)
            try? await Task.sleep(for: .seconds(1.5))
            guard let window = NSApp.windows.first(where: { $0.identifier?.rawValue.contains("Settings") == true }) else {
                return print("no settings window", NSApp.windows.map { $0.identifier?.rawValue ?? "-" })
            }
            window.orderFrontRegardless()
            for page in SettingsPage.allCases {
                UserDefaults.standard.set(page.rawValue, forKey: SettingsPage.key)
                try? await Task.sleep(for: .seconds(0.8))
                await visit(window, page.rawValue)
            }
            window.close()
            opener.close()
        }

        /// Glass is composited by the system, so the system captures the window. Nothing else on the screen is taken.
        private static func shoot(_ window: NSWindow, _ folder: URL, _ name: String) async {
            let capture = Process()
            capture.executableURL = URL(filePath: "/usr/sbin/screencapture")
            capture.arguments = ["-x", "-o", "-l\(window.windowNumber)", folder.appending(path: "\(name).png").path]
            try? capture.run()
            while capture.isRunning { try? await Task.sleep(for: .milliseconds(50)) }
        }

        /// Waits for a request sent through the real hook, then allows it once.
        private static func captureAsk(_ model: AppModel, _ controller: IslandController, _ folder: URL) async {
            for _ in 0..<45 where model.agents.asks.isEmpty { try? await Task.sleep(for: .seconds(0.2)) }
            guard let ask = model.agents.asks.first else { return }
            controller.expand(takingFocus: false)
            try? await Task.sleep(for: .seconds(1.5))
            save(controller.contentView, folder, "22-ask")
            model.agents.decide(ask, .allow)
            try? await Task.sleep(for: .seconds(1))
            controller.expand(takingFocus: false)
            model.island.show(.agents)
            try? await Task.sleep(for: .seconds(1))
            save(controller.contentView, folder, "23-sessions")
            model.notices.post(.timerFinished, source: "timer")
            model.notices.post(.agentWaitsInTerminal, source: "s1", subject: "tienda", detail: "Bash")
            model.island.show(.assistant)
            try? await Task.sleep(for: .seconds(1))
            save(controller.contentView, folder, "25-notices")
            controller.isPinned = false
            controller.collapse()
            try? await Task.sleep(for: .seconds(1))
            model.notices.post(.agentFinished, source: "s2", subject: "reportes")
            try? await Task.sleep(for: .seconds(1))
            save(controller.contentView, folder, "26-flash")
            controller.expand(takingFocus: false)
            controller.isPinned = true
            model.island.show(.mac)
            try? await Task.sleep(for: .seconds(1))
            save(controller.contentView, folder, "24-awake")
        }

        private static func save(_ view: NSView?, _ folder: URL, _ name: String) {
            guard let view, let rep = view.bitmapImageRepForCachingDisplay(in: view.bounds) else { return }
            view.cacheDisplay(in: view.bounds, to: rep)
            try? rep.representation(using: .png, properties: [:])?.write(to: folder.appending(path: "\(name).png"))
        }
    }

    /// Opens the real settings scene, which only SwiftUI can do.
    private struct SettingsOpener: View {
        @Environment(\.openSettings) private var openSettings

        var body: some View { Color.clear.onAppear { openSettings() } }
    }
#endif
