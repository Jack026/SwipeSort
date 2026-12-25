import AVFoundation
import Foundation
import Photos
import SwiftUI
import UIKit

@MainActor
final class SwipeSortViewModel: ObservableObject {
    @Published private(set) var snapshot: DeckSnapshot
    @Published private(set) var access: PhotoAccessState = .notDetermined
    @Published private(set) var isScanning = false
    @Published private(set) var isBusy = false
    @Published private(set) var currentImage: UIImage?
    @Published private(set) var imageLoaded = false
    @Published private(set) var toastMessage: String?
    @Published var activePlayer: AVPlayer?
    @Published var showingVideoSheet = false

    private let core = SwipeSortCore()
    private let media = MediaStore()
    private var thumbnailCache: [String: UIImage] = [:]
    private var cacheOrder: [String] = []
    private let maxCachedPreviews = 5
    private var imageTask: Task<Void, Never>?
    private var toastTask: Task<Void, Never>?
    private let sessionURL: URL

    init() {
        let appSupport = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first!
        try? FileManager.default.createDirectory(at: appSupport, withIntermediateDirectories: true)
        var url = appSupport.appendingPathComponent("session-v1")
        // Match Android's `allowBackup="false"` privacy guarantee.
        var resourceValues = URLResourceValues()
        resourceValues.isExcludedFromBackup = true
        try? url.setResourceValues(resourceValues)
        self.sessionURL = url

        if let saved = try? String(contentsOf: url, encoding: .utf8) {
            core.load(serialized: saved)
        }
        self.snapshot = core.snapshot()
        self.access = media.accessState()

        media.onLibraryChange { [weak self] in
            Task { @MainActor in
                await self?.refreshLibrary()
            }
        }
    }

    func handleBecomeActive() {
        access = media.accessState()
        if access.hasAccess && !isBusy {
            Task { await refreshLibrary() }
        }
    }

    func handleResignActive() {
        stopVideoPlayback()
    }

    func requestOrManageAccess() {
        switch access {
        case .notDetermined:
            Task {
                access = await media.requestAccess()
                if access.hasAccess {
                    await refreshLibrary()
                }
            }
        case .limited:
            media.presentLimitedLibraryPicker()
        case .full, .denied:
            media.openAppSettings()
        }
    }

    func refreshLibrary() async {
        access = media.accessState()
        guard access.hasAccess else {
            core.replaceItems([])
            thumbnailCache.removeAll()
            cacheOrder.removeAll()
            syncSnapshot()
            return
        }

        isScanning = true
        let items = await media.fetchCatalog()
        core.replaceItems(items)
        persistSession()
        isScanning = false
        syncSnapshot()
    }

    func setFilter(_ filter: MediaFilter) {
        guard !isBusy, !isScanning else { return }
        core.setFilter(filter)
        syncSnapshot()
    }

    func toggleBinScreen() {
        guard !isBusy, !isScanning else { return }
        let target: DeckScreen = snapshot.deckScreen == .bin ? .deck : .bin
        core.switchScreen(target)
        syncSnapshot()
    }

    func openReviewScreen() {
        guard !isBusy, !isScanning, snapshot.pendingCount > 0 else { return }
        core.switchScreen(.review)
        syncSnapshot()
    }

    func backToDeck() {
        guard !isBusy else { return }
        core.switchScreen(.deck)
        syncSnapshot()
    }

    func decide(_ choice: SwipeChoice, requirePreview: Bool = true) {
        guard !isBusy, !isScanning, snapshot.deckScreen == .deck, snapshot.current != nil else { return }
        if choice == .queue && requirePreview && !imageLoaded {
            showToast("Wait for the preview before queuing this item.")
            return
        }
        if !core.decide(choice) {
            showToast("Review the first \(snapshot.limit) items before queuing more.")
            return
        }
        let generator = UIImpactFeedbackGenerator(style: choice == .keep ? .light : .medium)
        generator.impactOccurred()
        persistSession()
        syncSnapshot()
    }

    func undoOrRemove() {
        guard !isBusy, !isScanning else { return }
        switch snapshot.deckScreen {
        case .deck:
            core.undo()
        case .review:
            core.unqueue()
        case .bin:
            core.switchScreen(.deck)
        }
        persistSession()
        syncSnapshot()
    }

    func stepPosition(delta: Int32) {
        guard !isBusy, !isScanning else { return }
        core.stepPosition(delta: delta)
        syncSnapshot()
    }

    func resetKeptItems() {
        guard !isBusy, !isScanning else { return }
        core.resetKept()
        persistSession()
        syncSnapshot()
    }

    func playCurrentVideo() {
        guard let item = snapshot.current, item.video, !isBusy else { return }
        Task {
            guard let playerItem = await media.loadPlayerItem(for: item.localIdentifier) else {
                showToast("Offline video preview unavailable (item may be in iCloud).")
                return
            }
            let player = AVPlayer(playerItem: playerItem)
            activePlayer = player
            showingVideoSheet = true
            player.play()
        }
    }

    func stopVideoPlayback() {
        activePlayer?.pause()
        activePlayer = nil
        showingVideoSheet = false
    }

    func submitQueueToRecentlyDeleted() {
        let plan = core.planned()
        guard !plan.isEmpty, !isBusy else { return }

        isBusy = true
        Task {
            // Re-scan and confirm item identities haven't mutated since queuing.
            let latest = await media.fetchCatalog()
            core.replaceItems(latest)
            let expectedKeys = plan.map(\.key)
            guard core.validateKeys(expectedKeys) else {
                isBusy = false
                syncSnapshot()
                showToast("An item changed. Please review the refreshed queue.")
                return
            }

            let ids = plan.map(\.localIdentifier)
            let result = await media.moveToRecentlyDeleted(localIdentifiers: ids)
            isBusy = false

            switch result {
            case .success(let count):
                for item in plan {
                    core.removeURI(item.uri)
                }
                persistSession()
                await refreshLibrary()
                showToast(count > 0 ? "Moved \(count) to Recently Deleted." : "No items moved.")
            case .failure:
                showToast("Cancelled. Your queue is unchanged.")
                syncSnapshot()
            }
        }
    }

    func openPhotosApp() {
        media.openPhotosApp()
    }

    func formattedPendingSize() -> String {
        SwipeSortCore.formatSize(snapshot.pendingBytes)
    }

    private func persistSession() {
        let body = core.save()
        let url = self.sessionURL
        Task.detached(priority: .utility) {
            try? body.write(to: url, atomically: true, encoding: .utf8)
            var values = URLResourceValues()
            values.isExcludedFromBackup = true
            var mutableURL = url
            try? mutableURL.setResourceValues(values)
        }
    }

    private func syncSnapshot() {
        snapshot = core.snapshot()
        loadCurrentPreview()
    }

    private func loadCurrentPreview() {
        imageTask?.cancel()
        guard let item = snapshot.current else {
            currentImage = nil
            imageLoaded = false
            return
        }

        if let cached = thumbnailCache[item.key] {
            currentImage = cached
            imageLoaded = true
            prefetchNext()
            return
        }

        currentImage = nil
        imageLoaded = false
        let targetKey = item.key
        let localId = item.localIdentifier
        let size = CGSize(width: 1080, height: 1440)

        imageTask = Task { [weak self] in
            guard let self else { return }
            let image = await self.media.loadThumbnail(for: localId, targetSize: size)
            guard !Task.isCancelled else { return }
            if let image {
                self.cacheImage(image, for: targetKey)
                if self.snapshot.current?.key == targetKey {
                    self.currentImage = image
                    self.imageLoaded = true
                }
                self.prefetchNext()
            }
        }
    }

    private func prefetchNext() {
        guard let next = snapshot.next, thumbnailCache[next.key] == nil else { return }
        let key = next.key
        let localId = next.localIdentifier
        Task.detached(priority: .background) { [weak self] in
            guard let self else { return }
            if let image = await self.media.loadThumbnail(for: localId, targetSize: CGSize(width: 900, height: 1200)) {
                await MainActor.run {
                    self.cacheImage(image, for: key)
                }
            }
        }
    }

    private func cacheImage(_ image: UIImage, for key: String) {
        thumbnailCache[key] = image
        cacheOrder.removeAll { $0 == key }
        cacheOrder.append(key)
        while cacheOrder.count > maxCachedPreviews {
            let evicted = cacheOrder.removeFirst()
            thumbnailCache.removeValue(forKey: evicted)
        }
    }

    private func showToast(_ message: String) {
        toastTask?.cancel()
        toastMessage = message
        toastTask = Task {
            try? await Task.sleep(nanoseconds: 2_600_000_000)
            if !Task.isCancelled {
                toastMessage = nil
            }
        }
    }
}
