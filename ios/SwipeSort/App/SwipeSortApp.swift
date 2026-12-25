import SwiftUI

@main
struct SwipeSortApp: App {
    @StateObject private var viewModel = SwipeSortViewModel()
    @Environment(\.scenePhase) private var scenePhase

    var body: some Scene {
        WindowGroup {
            ContentView(viewModel: viewModel)
                .preferredColorScheme(.light)
                .onChange(of: scenePhase) { phase in
                    switch phase {
                    case .active:
                        viewModel.handleBecomeActive()
                    case .background, .inactive:
                        viewModel.handleResignActive()
                    @unknown default:
                        break
                    }
                }
        }
    }
}
