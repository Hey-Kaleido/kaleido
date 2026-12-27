import Darwin
import Foundation
import KaleidoPorts

/// How busy the processor and the memory are, read from the kernel.
enum SystemLoad {
    private static let sample = Duration.milliseconds(400)

    /// Measures for a moment, because the kernel only counts since the Mac started.
    static func measure() async throws -> ToolOutcome {
        let before = try ticks()
        try? await Task.sleep(for: sample)
        let after = try ticks()
        let total = Double(after.total &- before.total), idle = Double(after.idle &- before.idle)
        return .load(
            processor: total > 0 ? 1 - idle / total : 0, usedMemory: try usedMemory(), totalMemory: Int64(ProcessInfo.processInfo.physicalMemory))
    }

    private static func ticks() throws -> (total: UInt64, idle: UInt64) {
        var info = host_cpu_load_info(), count = size(of: host_cpu_load_info.self)
        let status = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) { host_statistics(host, HOST_CPU_LOAD_INFO, $0, &count) }
        }
        guard status == KERN_SUCCESS else { throw ToolError.failed }
        let (user, system, idle, nice) = info.cpu_ticks
        return ([user, system, idle, nice].reduce(0) { $0 + UInt64($1) }, UInt64(idle))
    }

    /// The same sum Activity Monitor shows: apps, system and compressed.
    private static func usedMemory() throws -> Int64 {
        var info = vm_statistics64(), count = size(of: vm_statistics64.self)
        let status = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) { host_statistics64(host, HOST_VM_INFO64, $0, &count) }
        }
        guard status == KERN_SUCCESS else { throw ToolError.failed }
        let apps = Int64(info.internal_page_count) - Int64(info.purgeable_count)
        return (apps + Int64(info.wire_count) + Int64(info.compressor_page_count)) * Int64(getpagesize())
    }

    private static let host = mach_host_self()
    private static func size<Info>(of type: Info.Type) -> mach_msg_type_number_t {
        mach_msg_type_number_t(MemoryLayout<Info>.stride / MemoryLayout<integer_t>.stride)
    }
}
