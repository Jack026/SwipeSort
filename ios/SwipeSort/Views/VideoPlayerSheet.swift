import AVKit
import SwiftUI

struct VideoPlayerSheet: View {
    let player: AVPlayer
    let onClose: () -> Void

    var body: some View {
        NavigationStack {
            VideoPlayer(player: player)
                .ignoresSafeArea(edges: .bottom)
                .background(Color.black)
                .toolbar {
                    ToolbarItem(placement: .navigationBarTrailing) {
                        Button("Done", action: onClose)
                            .fontWeight(.semibold)
                    }
                }
                .onDisappear {
                    player.pause()
                }
        }
    }
}
