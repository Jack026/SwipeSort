import SwiftUI

struct ContentView: View {
    @ObservedObject var viewModel: SwipeSortViewModel
    @State private var dragOffset: CGSize = .zero
    @State private var cardWidth: CGFloat = 340

    var body: some View {
        ZStack {
            SwipeSortTheme.background
                .ignoresSafeArea()

            VStack(spacing: 0) {
                headerView
                statusBar
                    .padding(.top, 8)
                    .padding(.bottom, 10)

                cardContainer
                    .frame(maxWidth: .infinity, maxHeight: .infinity)

                footerView
                    .padding(.top, 10)
            }
            .padding(.horizontal, 16)
            .padding(.vertical, 8)

            if let toast = viewModel.toastMessage {
                VStack {
                    Spacer()
                    Text(toast)
                        .font(.system(size: 13.5, weight: .semibold))
                        .foregroundColor(.white)
                        .padding(.horizontal, 18)
                        .padding(.vertical, 11)
                        .background(SwipeSortTheme.textPrimary.opacity(0.92), in: Capsule())
                        .padding(.bottom, 140)
                        .transition(.move(edge: .bottom).combined(with: .opacity))
                }
                .animation(.spring(response: 0.28, dampingFraction: 0.85), value: viewModel.toastMessage)
            }
        }
        .sheet(isPresented: $viewModel.showingVideoSheet, onDismiss: {
            viewModel.stopVideoPlayback()
        }) {
            if let player = viewModel.activePlayer {
                VideoPlayerSheet(player: player) {
                    viewModel.stopVideoPlayback()
                }
            }
        }
    }

    // MARK: - Header

    private var headerView: some View {
        VStack(spacing: 10) {
            HStack(spacing: 9) {
                SwipeSortLogoMark(size: 32)
                Text("SwipeSort")
                    .font(.system(size: 23, weight: .bold))
                    .foregroundColor(SwipeSortTheme.textPrimary)
                    .tracking(-0.5)

                Spacer()

                Button(action: viewModel.requestOrManageAccess) {
                    Text(viewModel.access == .limited ? "Select" : "Access")
                        .font(.system(size: 14, weight: .semibold))
                        .foregroundColor(SwipeSortTheme.accent)
                        .padding(.horizontal, 10)
                        .frame(minHeight: 40)
                }

                Button(action: viewModel.toggleBinScreen) {
                    Text(viewModel.snapshot.deckScreen == .bin ? "Deck" : "Trash")
                        .font(.system(size: 14, weight: .medium))
                        .foregroundColor(SwipeSortTheme.textPrimary)
                        .padding(.horizontal, 12)
                        .frame(minHeight: 40)
                        .background(SwipeSortTheme.neutralButton, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                }
            }

            if viewModel.snapshot.deckScreen == .deck {
                HStack(spacing: 6) {
                    ForEach(MediaFilter.allCases) { filter in
                        let selected = viewModel.snapshot.mediaFilter == filter
                        Button {
                            viewModel.setFilter(filter)
                        } label: {
                            Text(filter.title)
                                .font(.system(size: 14, weight: .semibold))
                                .foregroundColor(selected ? .white : SwipeSortTheme.textPrimary)
                                .frame(maxWidth: .infinity, minHeight: 42)
                                .background(
                                    selected ? SwipeSortTheme.accent : SwipeSortTheme.neutralButton,
                                    in: RoundedRectangle(cornerRadius: 12, style: .continuous)
                                )
                        }
                    }
                }
            }
        }
    }

    private var statusBar: some View {
        Text(statusText)
            .font(.system(size: 13, weight: .medium))
            .foregroundColor(SwipeSortTheme.textSecondary)
            .multilineTextAlignment(.center)
            .frame(maxWidth: .infinity)
    }

    private var statusText: String {
        let s = viewModel.snapshot
        if viewModel.isScanning {
            return "Scanning local library…"
        }
        switch s.deckScreen {
        case .deck:
            if !viewModel.access.hasAccess {
                return "Offline · No network access · Private"
            }
            return "\(s.decided) of \(s.total) sorted · \(s.pendingCount) queued"
        case .review:
            return "Review queue · \(s.pendingCount) item\(s.pendingCount == 1 ? "" : "s") · \(viewModel.formattedPendingSize())"
        case .bin:
            return "Recently Deleted lives inside Apple Photos for ~30 days"
        }
    }

    // MARK: - Body

    @ViewBuilder
    private var cardContainer: some View {
        if viewModel.snapshot.deckScreen == .bin {
            recentlyDeletedView
        } else if !viewModel.access.hasAccess {
            emptyStateCard(
                title: viewModel.access == .denied ? "Photo access needed" : "Sort offline, privately",
                description: "SwipeSort only reads your local library. No internet permission, no uploads, and nothing moves until you confirm.",
                buttonTitle: viewModel.access == .denied ? "Open Settings" : "Grant Photo Access",
                action: viewModel.requestOrManageAccess
            )
        } else if let item = viewModel.snapshot.current {
            swipeCardView(item: item)
        } else if viewModel.snapshot.deckScreen == .review {
            emptyStateCard(
                title: "Queue is empty",
                description: "Swipe left on any photo or video to add it to your review queue.",
                buttonTitle: "Back to Deck",
                action: viewModel.backToDeck
            )
        } else if viewModel.snapshot.total == 0 {
            emptyStateCard(
                title: "No local items found",
                description: "Try switching filters or granting access to more photos.",
                buttonTitle: "Refresh Library",
                action: { Task { await viewModel.refreshLibrary() } }
            )
        } else {
            emptyStateCard(
                title: "All caught up",
                description: viewModel.snapshot.pendingCount > 0
                    ? "You've sorted every item in this filter. Review your \(viewModel.snapshot.pendingCount) queued items when ready."
                    : "Everything in this filter has been sorted.",
                buttonTitle: "Revisit kept items",
                action: viewModel.resetKeptItems
            )
        }
    }

    private func swipeCardView(item: MediaRecord) -> some View {
        let previewChoice = viewModel.snapshot.deckScreen == .deck
            ? SwipeSortCore.evaluateSwipe(dx: Float(dragOffset.width), dy: Float(dragOffset.height), width: Float(cardWidth))
            : nil

        return GeometryReader { geo in
            ZStack {
                RoundedRectangle(cornerRadius: 20, style: .continuous)
                    .fill(SwipeSortTheme.cardInk)

                if let image = viewModel.currentImage {
                    Image(uiImage: image)
                        .resizable()
                        .scaledToFit()
                        .clipShape(RoundedRectangle(cornerRadius: 18, style: .continuous))
                        .padding(4)
                } else {
                    VStack(spacing: 10) {
                        ProgressView()
                            .tint(SwipeSortTheme.lavenderSoft)
                        Text("Loading local preview…")
                            .font(.system(size: 13.5, weight: .medium))
                            .foregroundColor(SwipeSortTheme.lavenderSoft)
                    }
                }

                if item.video {
                    Button(action: viewModel.playCurrentVideo) {
                        Label("Play", systemImage: "play.fill")
                            .font(.system(size: 15, weight: .semibold))
                            .foregroundColor(SwipeSortTheme.textPrimary)
                            .padding(.horizontal, 22)
                            .padding(.vertical, 12)
                            .background(.white, in: Capsule())
                            .shadow(color: .black.opacity(0.25), radius: 8, y: 3)
                    }
                }

                // Bottom-left metadata pill
                VStack {
                    Spacer()
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(item.name)
                                .font(.system(size: 12.5, weight: .semibold))
                                .lineLimit(1)
                            HStack(spacing: 6) {
                                Text(SwipeSortCore.formatSize(item.size))
                                if let dur = item.formattedDuration {
                                    Text("· \(dur)")
                                }
                            }
                            .font(.system(size: 11.5, weight: .regular))
                            .opacity(0.88)
                        }
                        .foregroundColor(.white)
                        .padding(.horizontal, 12)
                        .padding(.vertical, 8)
                        .background(Color.black.opacity(0.62), in: RoundedRectangle(cornerRadius: 10, style: .continuous))
                        Spacer()
                    }
                    .padding(12)
                }

                // Live swipe decision badge
                if let choice = previewChoice {
                    VStack {
                        Text(choice == .keep ? "KEEP →" : "← QUEUE")
                            .font(.system(size: 18, weight: .bold))
                            .foregroundColor(choice == .keep ? SwipeSortTheme.keepForeground : SwipeSortTheme.queueForeground)
                            .padding(.horizontal, 22)
                            .padding(.vertical, 10)
                            .background(
                                choice == .keep ? SwipeSortTheme.keepBackground : SwipeSortTheme.queueBackground,
                                in: Capsule()
                            )
                            .padding(.top, 20)
                        Spacer()
                    }
                }
            }
            .frame(width: geo.size.width, height: geo.size.height)
            .offset(x: viewModel.snapshot.deckScreen == .deck ? dragOffset.width : 0,
                    y: viewModel.snapshot.deckScreen == .deck ? dragOffset.height * 0.2 : 0)
            .rotationEffect(.degrees(viewModel.snapshot.deckScreen == .deck ? Double(dragOffset.width / 22) : 0))
            .gesture(
                DragGesture(minimumDistance: 8)
                    .onChanged { value in
                        guard viewModel.snapshot.deckScreen == .deck, !viewModel.isBusy else { return }
                        cardWidth = max(1, geo.size.width)
                        dragOffset = value.translation
                    }
                    .onEnded { value in
                        guard viewModel.snapshot.deckScreen == .deck, !viewModel.isBusy else {
                            withAnimation(.spring(response: 0.28, dampingFraction: 0.8)) {
                                dragOffset = .zero
                            }
                            return
                        }
                        let decided = SwipeSortCore.evaluateSwipe(
                            dx: Float(value.translation.width),
                            dy: Float(value.translation.height),
                            width: Float(max(1, geo.size.width))
                        )
                        withAnimation(.spring(response: 0.26, dampingFraction: 0.82)) {
                            dragOffset = .zero
                        }
                        if let choice = decided {
                            viewModel.decide(choice)
                        }
                    }
            )
            .onAppear {
                cardWidth = max(1, geo.size.width)
            }
        }
    }

    private var recentlyDeletedView: some View {
        emptyStateCard(
            title: "Recently Deleted",
            description: "On iOS, items approved in SwipeSort move to Apple Photos' Recently Deleted album, where you can restore them for up to 30 days. iOS does not let third-party apps restore items directly without opening Photos.",
            buttonTitle: "Open Apple Photos",
            action: viewModel.openPhotosApp
        )
    }

    private func emptyStateCard(title: String, description: String, buttonTitle: String, action: @escaping () -> Void) -> some View {
        VStack(spacing: 14) {
            SwipeSortLogoMark(size: 56)
            Text(title)
                .font(.system(size: 23, weight: .bold))
                .foregroundColor(SwipeSortTheme.textPrimary)
                .multilineTextAlignment(.center)
            Text(description)
                .font(.system(size: 14.5))
                .foregroundColor(SwipeSortTheme.textMuted)
                .multilineTextAlignment(.center)
                .lineSpacing(3)
                .padding(.horizontal, 12)
            Button(action: action) {
                Text(buttonTitle)
                    .font(.system(size: 15, weight: .semibold))
                    .foregroundColor(.white)
                    .padding(.horizontal, 22)
                    .frame(minHeight: 48)
                    .background(SwipeSortTheme.accent, in: RoundedRectangle(cornerRadius: 16, style: .continuous))
            }
            .padding(.top, 4)
        }
        .padding(24)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(SwipeSortTheme.surface, in: RoundedRectangle(cornerRadius: 20, style: .continuous))
    }

    // MARK: - Footer

    private var footerView: some View {
        let s = viewModel.snapshot
        return VStack(spacing: 10) {
            if s.deckScreen == .deck && viewModel.access.hasAccess && s.current != nil {
                HStack(spacing: 8) {
                    Button {
                        viewModel.decide(.queue)
                    } label: {
                        Text("← Queue")
                            .font(.system(size: 16, weight: .semibold))
                            .foregroundColor(SwipeSortTheme.queueForeground)
                            .frame(maxWidth: .infinity, minHeight: 54)
                            .background(SwipeSortTheme.queueBackground, in: RoundedRectangle(cornerRadius: 16, style: .continuous))
                    }

                    Button(action: viewModel.undoOrRemove) {
                        Text("Undo")
                            .font(.system(size: 14, weight: .semibold))
                            .foregroundColor(SwipeSortTheme.textPrimary)
                            .padding(.horizontal, 14)
                            .frame(minHeight: 54)
                            .background(SwipeSortTheme.neutralButton, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
                    }
                    .disabled(!s.hasHistory)
                    .opacity(s.hasHistory ? 1 : 0.45)

                    Button {
                        viewModel.decide(.keep)
                    } label: {
                        Text("Keep →")
                            .font(.system(size: 16, weight: .semibold))
                            .foregroundColor(SwipeSortTheme.keepForeground)
                            .frame(maxWidth: .infinity, minHeight: 54)
                            .background(SwipeSortTheme.keepBackground, in: RoundedRectangle(cornerRadius: 16, style: .continuous))
                    }
                }
            } else if s.deckScreen == .review && s.indicesCount > 0 {
                HStack(spacing: 8) {
                    Button {
                        viewModel.stepPosition(delta: -1)
                    } label: {
                        Text("← Prev")
                            .font(.system(size: 15, weight: .semibold))
                            .foregroundColor(SwipeSortTheme.textPrimary)
                            .frame(maxWidth: .infinity, minHeight: 50)
                            .background(SwipeSortTheme.neutralButton, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
                    }
                    .disabled(s.pos == 0)

                    Button(action: viewModel.undoOrRemove) {
                        Text("Remove")
                            .font(.system(size: 14, weight: .semibold))
                            .foregroundColor(SwipeSortTheme.queueForeground)
                            .padding(.horizontal, 16)
                            .frame(minHeight: 50)
                            .background(SwipeSortTheme.queueBackground, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
                    }

                    Button {
                        viewModel.stepPosition(delta: 1)
                    } label: {
                        Text("Next →")
                            .font(.system(size: 15, weight: .semibold))
                            .foregroundColor(SwipeSortTheme.textPrimary)
                            .frame(maxWidth: .infinity, minHeight: 50)
                            .background(SwipeSortTheme.neutralButton, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
                    }
                    .disabled(s.pos + 1 >= s.indicesCount)
                }
            }

            primaryFooterButton
        }
    }

    @ViewBuilder
    private var primaryFooterButton: some View {
        let s = viewModel.snapshot
        switch s.deckScreen {
        case .deck:
            Button(action: viewModel.openReviewScreen) {
                Text(s.pendingCount > 0
                     ? "Review queue (\(s.pendingCount) · \(viewModel.formattedPendingSize()))"
                     : "Queue is empty")
                    .font(.system(size: 15, weight: .semibold))
                    .foregroundColor(.white)
                    .frame(maxWidth: .infinity, minHeight: 50)
                    .background(
                        s.pendingCount > 0 ? SwipeSortTheme.accent : SwipeSortTheme.accent.opacity(0.45),
                        in: RoundedRectangle(cornerRadius: 16, style: .continuous)
                    )
            }
            .disabled(s.pendingCount == 0 || viewModel.isBusy)

        case .review:
            Button(action: viewModel.submitQueueToRecentlyDeleted) {
                Text(viewModel.isBusy ? "Checking selection…" : "Move \(s.pendingCount) to Recently Deleted")
                    .font(.system(size: 15, weight: .semibold))
                    .foregroundColor(.white)
                    .frame(maxWidth: .infinity, minHeight: 50)
                    .background(SwipeSortTheme.accent, in: RoundedRectangle(cornerRadius: 16, style: .continuous))
            }
            .disabled(viewModel.isBusy || s.pendingCount == 0)

        case .bin:
            Button(action: viewModel.backToDeck) {
                Text("Back to Deck")
                    .font(.system(size: 15, weight: .semibold))
                    .foregroundColor(.white)
                    .frame(maxWidth: .infinity, minHeight: 50)
                    .background(SwipeSortTheme.accent, in: RoundedRectangle(cornerRadius: 16, style: .continuous))
            }
        }
    }
}
