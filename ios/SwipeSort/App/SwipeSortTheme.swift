import SwiftUI

/// Exact brand palette mirrored from Android `res/values/styles.xml` and `res/drawable/*.xml`.
enum SwipeSortTheme {
    static let background = Color(hex: 0xF8F8F4)
    static let surface = Color(hex: 0xEAE6FF)
    static let cardInk = Color(hex: 0x29263F)
    static let textPrimary = Color(hex: 0x242337)
    static let textSecondary = Color(hex: 0x666478)
    static let textMuted = Color(hex: 0x554E73)
    static let accent = Color(hex: 0x5544C5)
    static let accentDark = Color(hex: 0x3D308F)
    static let lavender = Color(hex: 0xB6A9FF)
    static let lavenderSoft = Color(hex: 0xE5DEFA)
    static let keepBackground = Color(hex: 0xCBF1DF)
    static let keepForeground = Color(hex: 0x12523B)
    static let queueBackground = Color(hex: 0xFFE1DB)
    static let queueForeground = Color(hex: 0x972B26)
    static let neutralButton = Color(hex: 0xECEBF2)
}

extension Color {
    init(hex: UInt32, alpha: Double = 1.0) {
        self.init(
            .sRGB,
            red: Double((hex >> 16) & 0xFF) / 255.0,
            green: Double((hex >> 8) & 0xFF) / 255.0,
            blue: Double(hex & 0xFF) / 255.0,
            opacity: alpha
        )
    }
}

/// Vector recreation of Android `res/drawable/icon.xml`.
struct SwipeSortLogoMark: View {
    var size: CGFloat = 32

    var body: some View {
        ZStack {
            RoundedRectangle(cornerRadius: size * 0.30, style: .continuous)
                .fill(SwipeSortTheme.accent)

            RoundedRectangle(cornerRadius: size * 0.11, style: .continuous)
                .fill(SwipeSortTheme.lavender)
                .frame(width: size * 0.38, height: size * 0.52)
                .rotationEffect(.degrees(-13))
                .offset(x: -size * 0.11, y: size * 0.02)

            ZStack {
                RoundedRectangle(cornerRadius: size * 0.11, style: .continuous)
                    .fill(Color(hex: 0xF9F7FF))
                    .frame(width: size * 0.43, height: size * 0.56)

                Path { path in
                    let w = size * 0.24
                    let h = size * 0.17
                    path.move(to: CGPoint(x: -w * 0.5, y: h * 0.0))
                    path.addLine(to: CGPoint(x: -w * 0.14, y: h * 0.42))
                    path.addLine(to: CGPoint(x: w * 0.5, y: -h * 0.42))
                }
                .stroke(
                    SwipeSortTheme.accentDark,
                    style: StrokeStyle(lineWidth: size * 0.06, lineCap: .round, lineJoin: .round)
                )
            }
            .rotationEffect(.degrees(10))
            .offset(x: size * 0.07, y: 0)
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }
}
