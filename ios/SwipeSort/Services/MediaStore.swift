import AVFoundation
import Foundation
import Photos
import PhotosUI
import UIKit

enum PhotoAccessState: Equatable {
    case notDetermined
    case denied
    case limited
    case full

    var hasAccess: Bool {
        self == .limited || self == .full
    }
}

/// Offline PhotoKit gateway — zero network calls, supports Full and Limited photo access.
final class MediaStore: NSObject, PHPhotoLibraryChangeObserver {
    private let imageManager = PHCachingImageManager()
    private var changeHandler: (() -> Void)?

    override init() {
        super.init()
        PHPhotoLibrary.shared().register(self)
    }

    deinit {
        PHPhotoLibrary.shared().unregisterChangeObserver(self)
    }

    func onLibraryChange(_ handler: @escaping () -> Void) {
        self.changeHandler = handler
    }

    func photoLibraryDidChange(_ changeInstance: PHChange) {
        DispatchQueue.main.async { [weak self] in
            self?.changeHandler?()
        }
    }

    func accessState() -> PhotoAccessState {
        switch PHPhotoLibrary.authorizationStatus(for: .readWrite) {
        case .notDetermined:
            return .notDetermined
        case .limited:
            return .limited
        case .authorized:
            return .full
        case .denied, .restricted:
            return .denied
        @unknown default:
            return .denied
        }
    }

    func requestAccess() async -> PhotoAccessState {
        let status = await PHPhotoLibrary.requestAuthorization(for: .readWrite)
        switch status {
        case .limited: return .limited
        case .authorized: return .full
        case .notDetermined: return .notDetermined
        default: return .denied
        }
    }

    /// Scans local photos and videos accessible under the current authorization level.
    func fetchCatalog() async -> [MediaInput] {
        await Task.detached(priority: .userInitiated) {
            let options = PHFetchOptions()
            options.sortDescriptors = [NSSortDescriptor(key: "creationDate", ascending: false)]
            options.predicate = NSPredicate(
                format: "mediaType == %d OR mediaType == %d",
                PHAssetMediaType.image.rawValue,
                PHAssetMediaType.video.rawValue
            )

            let assets = PHAsset.fetchAssets(with: options)
            var results: [MediaInput] = []
            results.reserveCapacity(assets.count)

            assets.enumerateObjects { asset, _, _ in
                let resources = PHAssetResource.assetResources(for: asset)
                let primaryResource = resources.first(where: {
                    $0.type == .photo || $0.type == .video
                }) ?? resources.first

                let filename = primaryResource?.originalFilename ?? (asset.mediaType == .video ? "Video.MOV" : "Photo.HEIC")
                let byteSize = (primaryResource?.value(forKey: "fileSize") as? NSNumber)?.int64Value ?? 0
                let added = Int64(asset.creationDate?.timeIntervalSince1970 ?? 0)
                let modified = Int64(asset.modificationDate?.timeIntervalSince1970 ?? Double(added))
                let duration = asset.mediaType == .video ? Int64(asset.duration.rounded()) : 0

                results.append(
                    MediaInput(
                        uri: "ph://\(asset.localIdentifier)",
                        name: filename,
                        video: asset.mediaType == .video,
                        size: max(0, byteSize),
                        added: added,
                        modified: modified,
                        duration: duration
                    )
                )
            }
            return results
        }.value
    }

    func fetchAsset(localIdentifier: String) -> PHAsset? {
        let fetched = PHAsset.fetchAssets(withLocalIdentifiers: [localIdentifier], options: nil)
        return fetched.firstObject
    }

    func loadThumbnail(for localIdentifier: String, targetSize: CGSize) async -> UIImage? {
        guard let asset = fetchAsset(localIdentifier: localIdentifier) else { return nil }
        return await withCheckedContinuation { continuation in
            let options = PHImageRequestOptions()
            options.deliveryMode = .highQualityFormat
            options.resizeMode = .fast
            options.isNetworkAccessAllowed = false // Strictly offline — never downloads from iCloud.
            options.isSynchronous = false

            var resumed = false
            imageManager.requestImage(
                for: asset,
                targetSize: targetSize,
                contentMode: .aspectFit,
                options: options
            ) { image, info in
                let isDegraded = (info?[PHImageResultIsDegradedKey] as? Bool) ?? false
                if !isDegraded && !resumed {
                    resumed = true
                    continuation.resume(returning: image)
                }
            }
        }
    }

    func loadPlayerItem(for localIdentifier: String) async -> AVPlayerItem? {
        guard let asset = fetchAsset(localIdentifier: localIdentifier), asset.mediaType == .video else {
            return nil
        }
        return await withCheckedContinuation { continuation in
            let options = PHVideoRequestOptions()
            options.deliveryMode = .automatic
            options.isNetworkAccessAllowed = false // Strictly offline.
            imageManager.requestPlayerItem(forVideo: asset, options: options) { item, _ in
                continuation.resume(returning: item)
            }
        }
    }

    /// Asks iOS to move validated items to Photos → Recently Deleted using Apple's mandatory confirmation sheet.
    func moveToRecentlyDeleted(localIdentifiers: [String]) async -> Result<Int, Error> {
        let fetched = PHAsset.fetchAssets(withLocalIdentifiers: localIdentifiers, options: nil)
        guard fetched.count > 0 else {
            return .success(0)
        }
        return await withCheckedContinuation { continuation in
            PHPhotoLibrary.shared().performChanges({
                PHAssetChangeRequest.deleteAssets(fetched)
            }) { success, error in
                if success {
                    continuation.resume(returning: .success(fetched.count))
                } else {
                    continuation.resume(returning: .failure(error ?? NSError(
                        domain: "app.swipesort.ios",
                        code: 1,
                        userInfo: [NSLocalizedDescriptionKey: "Cancelled or unavailable. Queue preserved."]
                    )))
                }
            }
        }
    }

    /// Opens the Limited Photo Library selection sheet on top of the active window scene.
    @MainActor
    func presentLimitedLibraryPicker() {
        guard let scene = UIApplication.shared.connectedScenes.first as? UIWindowScene,
              let root = scene.windows.first(where: { $0.isKeyWindow })?.rootViewController else {
            return
        }
        var top = root
        while let presented = top.presentedViewController {
            top = presented
        }
        PHPhotoLibrary.shared().presentLimitedLibraryPicker(from: top)
    }

    @MainActor
    func openAppSettings() {
        guard let url = URL(string: UIApplication.openSettingsURLString) else { return }
        UIApplication.shared.open(url)
    }

    @MainActor
    func openPhotosApp() {
        guard let url = URL(string: "photos-redirect://") else { return }
        UIApplication.shared.open(url)
    }
}
