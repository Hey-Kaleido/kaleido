import Foundation
import KaleidoPorts
import Security

/// Keeps secrets in the user's login Keychain. They never sync to iCloud.
public struct KeychainStore: SecretStore {
    private let service: String

    /// Uses items that belong to `service`.
    public init(service: String = "com.heykaleido.mac.keys") { self.service = service }

    /// Whether a secret exists, without reading it.
    public func contains(_ name: String) -> Bool { SecItemCopyMatching(query(name) as CFDictionary, nil) == errSecSuccess }

    /// Reads a secret. macOS may ask the user first.
    public func read(_ name: String) throws -> String? {
        var item: CFTypeRef?
        let request = query(name).merging([kSecReturnData as String: true]) { $1 }
        let status = SecItemCopyMatching(request as CFDictionary, &item)
        if status == errSecItemNotFound { return nil }
        try check(status)
        return (item as? Data).map { String(decoding: $0, as: UTF8.self) }
    }

    /// Stores a secret, replacing the previous one.
    public func save(_ secret: String, for name: String) throws {
        try delete(name)
        let label = "Kaleido (\(name))"
        let item = query(name).merging([kSecValueData as String: Data(secret.utf8), kSecAttrLabel as String: label]) { $1 }
        try check(SecItemAdd(item as CFDictionary, nil))
    }

    /// Erases a secret, if there is one.
    public func delete(_ name: String) throws {
        let status = SecItemDelete(query(name) as CFDictionary)
        if status != errSecItemNotFound { try check(status) }
    }

    private func query(_ name: String) -> [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword, kSecAttrService as String: service, kSecAttrAccount as String: name,
            kSecAttrSynchronizable as String: false,
        ]
    }

    private func check(_ status: OSStatus) throws {
        if status != errSecSuccess { throw NSError(domain: NSOSStatusErrorDomain, code: Int(status)) }
    }
}
