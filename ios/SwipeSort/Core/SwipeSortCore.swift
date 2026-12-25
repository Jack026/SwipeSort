import Foundation

enum DeckScreen: UInt8, Codable {
    case deck = 0
    case review = 1
    case bin = 2
}

enum MediaFilter: UInt8, CaseIterable, Identifiable {
    case all = 0
    case photos = 1
    case videos = 2

    var id: UInt8 { rawValue }

    var title: String {
        switch self {
        case .all: return "All"
        case .photos: return "Photos"
        case .videos: return "Videos"
        }
    }
}

enum SwipeChoice: UInt8 {
    case keep = 0
    case queue = 1
}

struct MediaRecord: Codable, Equatable, Identifiable {
    let uri: String
    let name: String
    let video: Bool
    let size: Int64
    let added: Int64
    let generation: Int64
    let modified: Int64
    let duration: Int64
    let expires: Int64
    let trash: Bool
    let key: String

    var id: String { key }

    var localIdentifier: String {
        uri.hasPrefix("ph://") ? String(uri.dropFirst(5)) : uri
    }

    var formattedDuration: String? {
        guard video, duration > 0 else { return nil }
        let minutes = duration / 60
        let seconds = duration % 60
        return String(format: "%d:%02d", minutes, seconds)
    }
}

struct DeckSnapshot: Codable {
    let screen: UInt8
    let filter: UInt8
    let pos: Int
    let total: Int
    let decided: Int
    let indicesCount: Int
    let pendingCount: Int
    let pendingBytes: Int64
    let limit: Int
    let hasHistory: Bool
    let current: MediaRecord?
    let next: MediaRecord?

    var deckScreen: DeckScreen { DeckScreen(rawValue: screen) ?? .deck }
    var mediaFilter: MediaFilter { MediaFilter(rawValue: filter) ?? .all }
}

/// Safe Swift wrapper around the shared Rust sorting engine (`src/model.rs` via `swipesort_core.h`).
final class SwipeSortCore {
    private let handle: OpaquePointer
    private let decoder = JSONDecoder()

    init() {
        guard let deck = ss_deck_new() else {
            fatalError("Failed to initialize Rust Deck engine")
        }
        self.handle = deck
    }

    deinit {
        ss_deck_free(handle)
    }

    func load(serialized: String) {
        serialized.withCString { ptr in
            ss_deck_load(handle, ptr)
        }
    }

    func save() -> String {
        guard let ptr = ss_deck_save(handle) else { return "" }
        defer { ss_string_free(ptr) }
        return String(cString: ptr)
    }

    func replaceItems(_ items: [MediaInput]) {
        ss_deck_clear_items(handle)
        for item in items {
            item.uri.withCString { uriPtr in
                item.name.withCString { namePtr in
                    ss_deck_push_item(
                        handle,
                        uriPtr,
                        namePtr,
                        item.video,
                        item.size,
                        item.added,
                        item.modified,
                        item.duration,
                        false
                    )
                }
            }
        }
        ss_deck_reconcile(handle)
    }

    func switchScreen(_ screen: DeckScreen) {
        ss_deck_switch_screen(handle, screen.rawValue)
    }

    func setFilter(_ filter: MediaFilter) {
        ss_deck_set_filter(handle, filter.rawValue)
    }

    func stepPosition(delta: Int32) {
        ss_deck_step_pos(handle, delta)
    }

    @discardableResult
    func decide(_ choice: SwipeChoice) -> Bool {
        ss_deck_decide(handle, choice.rawValue)
    }

    func undo() {
        ss_deck_undo(handle)
    }

    func unqueue() {
        ss_deck_unqueue(handle)
    }

    func resetKept() {
        ss_deck_reset_kept(handle)
    }

    func removeURI(_ uri: String) {
        uri.withCString { ptr in
            ss_deck_remove_uri(handle, ptr)
        }
    }

    func snapshot() -> DeckSnapshot {
        guard let ptr = ss_deck_snapshot_json(handle) else {
            return DeckSnapshot(
                screen: 0, filter: 0, pos: 0, total: 0, decided: 0,
                indicesCount: 0, pendingCount: 0, pendingBytes: 0,
                limit: 100, hasHistory: false, current: nil, next: nil
            )
        }
        defer { ss_string_free(ptr) }
        let data = Data(String(cString: ptr).utf8)
        return (try? decoder.decode(DeckSnapshot.self, from: data)) ?? DeckSnapshot(
            screen: 0, filter: 0, pos: 0, total: 0, decided: 0,
            indicesCount: 0, pendingCount: 0, pendingBytes: 0,
            limit: 100, hasHistory: false, current: nil, next: nil
        )
    }

    func planned() -> [MediaRecord] {
        guard let ptr = ss_deck_planned_json(handle) else { return [] }
        defer { ss_string_free(ptr) }
        let data = Data(String(cString: ptr).utf8)
        return (try? decoder.decode([MediaRecord].self, from: data)) ?? []
    }

    func validateKeys(_ keys: [String]) -> Bool {
        let payload = keys.joined(separator: "\n")
        return payload.withCString { ptr in
            ss_deck_validate_keys(handle, ptr)
        }
    }

    static func evaluateSwipe(dx: Float, dy: Float, width: Float) -> SwipeChoice? {
        switch ss_swipe_choice(dx, dy, width) {
        case 0: return .keep
        case 1: return .queue
        default: return nil
        }
    }

    static func formatSize(_ bytes: Int64) -> String {
        guard let ptr = ss_format_size(bytes) else { return "0 KB" }
        defer { ss_string_free(ptr) }
        return String(cString: ptr)
    }
}

struct MediaInput {
    let uri: String
    let name: String
    let video: Bool
    let size: Int64
    let added: Int64
    let modified: Int64
    let duration: Int64
}
