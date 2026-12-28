import KaleidoCore
import KaleidoPorts
import MapKit

/// Finds towns with Apple Maps. It never asks where this Mac is.
public struct MapTownFinder: TownFinder {
    /// Needs no key and no permission.
    public init() {}

    /// Sends only the name to Apple.
    public func towns(named name: String) async throws -> [Town] {
        guard let request = MKGeocodingRequest(addressString: name) else { return [] }
        do {
            return try await request.mapItems.compactMap { item in
                let place = item.addressRepresentations?.cityWithContext ?? item.name ?? name
                return townAt(name: place, latitude: item.location.coordinate.latitude, longitude: item.location.coordinate.longitude)
            }
        } catch let error as MKError where error.code == .placemarkNotFound { return [] }
    }
}
