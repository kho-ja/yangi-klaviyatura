#!/usr/bin/env swift
// macOS ilova belgisi (.icns) va 6 ta Retina (@2x, 36x36) menyu paneli PNG
// tasvirlarini CoreGraphics orqali yaratadi.
// Ishga tushirish: swift crates/daemon-macos/assets/generate_icons.swift

import AppKit
import CoreGraphics
import Foundation

struct RGBA {
    let r: CGFloat
    let g: CGFloat
    let b: CGFloat
    let a: CGFloat

    init(hex: UInt32, alpha: CGFloat = 1.0) {
        self.r = CGFloat((hex >> 16) & 0xFF) / 255.0
        self.g = CGFloat((hex >> 8) & 0xFF) / 255.0
        self.b = CGFloat(hex & 0xFF) / 255.0
        self.a = alpha
    }

    var cgColor: CGColor {
        CGColor(colorSpace: CGColorSpaceCreateDeviceRGB(), components: [r, g, b, a])!
    }
}

func makeContext(width: Int, height: Int) -> (NSBitmapImageRep, CGContext) {
    let rep = NSBitmapImageRep(
        bitmapDataPlanes: nil,
        pixelsWide: width,
        pixelsHigh: height,
        bitsPerSample: 8,
        samplesPerPixel: 4,
        hasAlpha: true,
        isPlanar: false,
        colorSpaceName: .deviceRGB,
        bytesPerRow: width * 4,
        bitsPerPixel: 32
    )!
    let ctx = NSGraphicsContext(bitmapImageRep: rep)!.cgContext
    ctx.setAllowsAntialiasing(true)
    ctx.setShouldAntialias(true)
    ctx.interpolationQuality = .high
    // CoreGraphics bottom-left -> top-left coordinate system so geometry matches journey.slint.
    ctx.translateBy(x: 0, y: CGFloat(height))
    ctx.scaleBy(x: 1, y: -1)
    return (rep, ctx)
}

func writePNG(_ rep: NSBitmapImageRep, to url: URL) throws {
    guard let data = rep.representation(using: .png, properties: [:]) else {
        throw NSError(domain: "generate_icons", code: 1, userInfo: [NSLocalizedDescriptionKey: "PNG encoding failed"])
    }
    try data.write(to: url, options: .atomic)
}

func drawRoundedRectPath(_ rect: CGRect, radius: CGFloat) -> CGPath {
    CGPath(roundedRect: rect, cornerWidth: radius, cornerHeight: radius, transform: nil)
}

/// journey.slint uslubidagi jilmaygan "Ö" yuzchasini chizadi.
func drawSmilingOFace(
    in ctx: CGContext,
    box: CGRect,
    color: CGColor,
    elongatedLeftDot: Bool = false,
    mouthMode: String = "smile"
) {
    let w = box.width
    let h = box.height

    ctx.saveGState()
    ctx.setFillColor(color)
    ctx.setStrokeColor(color)

    // Ikki nuqta (Ö ustidagi nuqtalar / ko'zlar)
    let dotDiameter = w * 0.175
    let leftDotW = dotDiameter
    let leftDotH = elongatedLeftDot ? dotDiameter * 1.55 : dotDiameter
    let leftDotRect = CGRect(
        x: box.minX + w * 0.18,
        y: box.minY + h * (elongatedLeftDot ? 0.10 : 0.14),
        width: leftDotW,
        height: leftDotH
    )
    let rightDotRect = CGRect(
        x: box.minX + w * 0.645,
        y: box.minY + h * 0.14,
        width: dotDiameter,
        height: dotDiameter
    )

    ctx.addPath(drawRoundedRectPath(leftDotRect, radius: dotDiameter / 2.0))
    ctx.addPath(drawRoundedRectPath(rightDotRect, radius: dotDiameter / 2.0))
    ctx.fillPath()

    // Og'iz / jilmayish chizig'i
    ctx.setLineWidth(w * 0.115)
    ctx.setLineCap(.round)
    ctx.setLineJoin(.round)

    switch mouthMode {
    case "smile":
        ctx.move(to: CGPoint(x: box.minX + w * 0.15, y: box.minY + h * 0.54))
        ctx.addQuadCurve(
            to: CGPoint(x: box.minX + w * 0.85, y: box.minY + h * 0.54),
            control: CGPoint(x: box.minX + w * 0.50, y: box.minY + h * 1.05)
        )
        ctx.strokePath()
    case "flat":
        ctx.move(to: CGPoint(x: box.minX + w * 0.22, y: box.minY + h * 0.70))
        ctx.addLine(to: CGPoint(x: box.minX + w * 0.78, y: box.minY + h * 0.70))
        ctx.strokePath()
    case "frown":
        ctx.move(to: CGPoint(x: box.minX + w * 0.18, y: box.minY + h * 0.80))
        ctx.addQuadCurve(
            to: CGPoint(x: box.minX + w * 0.82, y: box.minY + h * 0.80),
            control: CGPoint(x: box.minX + w * 0.50, y: box.minY + h * 0.44)
        )
        ctx.strokePath()
    default:
        break
    }

    ctx.restoreGState()
}

/// macOS ilova belgisi (16..1024 px kvadrat).
func renderAppIcon(size: Int) -> NSBitmapImageRep {
    let (rep, ctx) = makeContext(width: size, height: size)
    let s = CGFloat(size)

    // macOS Big Sur+ squircle cheti: ~9.8% tashqi bo'shliq
    let inset = s * 0.098
    let tileRect = CGRect(x: inset, y: inset, width: s - inset * 2.0, height: s - inset * 2.0)
    let cornerRadius = tileRect.width * 0.225
    let tilePath = drawRoundedRectPath(tileRect, radius: cornerRadius)

    // Yengil pastki soya
    ctx.saveGState()
    ctx.setShadow(
        offset: CGSize(width: 0, height: -s * 0.018),
        blur: s * 0.035,
        color: RGBA(hex: 0x000000, alpha: 0.34).cgColor
    )
    ctx.addPath(tilePath)
    ctx.setFillColor(RGBA(hex: 0x086756).cgColor)
    ctx.fillPath()
    ctx.restoreGState()

    // Chuqur teal gradient fon (#086756 -> #10464a -> #072228)
    ctx.saveGState()
    ctx.addPath(tilePath)
    ctx.clip()

    let colors = [
        RGBA(hex: 0x0B7A66).cgColor,
        RGBA(hex: 0x086756).cgColor,
        RGBA(hex: 0x10464A).cgColor,
        RGBA(hex: 0x072027).cgColor,
    ] as CFArray
    let locations: [CGFloat] = [0.0, 0.32, 0.72, 1.0]
    let gradient = CGGradient(
        colorsSpace: CGColorSpaceCreateDeviceRGB(),
        colors: colors,
        locations: locations
    )!
    ctx.drawLinearGradient(
        gradient,
        start: CGPoint(x: tileRect.minX + tileRect.width * 0.15, y: tileRect.minY),
        end: CGPoint(x: tileRect.maxX - tileRect.width * 0.1, y: tileRect.maxY),
        options: []
    )

    // Yuqori ichki yorug'lik jilosi
    let glowColors = [
        RGBA(hex: 0xAAF6D8, alpha: 0.22).cgColor,
        RGBA(hex: 0xAAF6D8, alpha: 0.0).cgColor,
    ] as CFArray
    let glow = CGGradient(
        colorsSpace: CGColorSpaceCreateDeviceRGB(),
        colors: glowColors,
        locations: [0.0, 1.0]
    )!
    ctx.drawRadialGradient(
        glow,
        startCenter: CGPoint(x: tileRect.midX, y: tileRect.minY + tileRect.height * 0.12),
        startRadius: 0,
        endCenter: CGPoint(x: tileRect.midX, y: tileRect.minY + tileRect.height * 0.12),
        endRadius: tileRect.width * 0.75,
        options: []
    )

    // Ichki nozik hoshiya
    ctx.addPath(drawRoundedRectPath(tileRect.insetBy(dx: max(0.5, s * 0.004), dy: max(0.5, s * 0.004)), radius: cornerRadius))
    ctx.setStrokeColor(RGBA(hex: 0xAAF6D8, alpha: 0.28).cgColor)
    ctx.setLineWidth(max(1.0, s * 0.008))
    ctx.strokePath()
    ctx.restoreGState()

    // Mint #aaf6d8 jilmaygan Ö yuzchasi
    let faceSize = tileRect.width * 0.56
    let faceBox = CGRect(
        x: tileRect.midX - faceSize / 2.0,
        y: tileRect.midY - faceSize * 0.46,
        width: faceSize,
        height: faceSize
    )
    drawSmilingOFace(in: ctx, box: faceBox, color: RGBA(hex: 0xAAF6D8).cgColor)

    return rep
}

struct TraySpec {
    let filename: String
    let topHex: UInt32
    let bottomHex: UInt32
    let fgHex: UInt32
    let ringHex: UInt32
    let ringAlpha: CGFloat
    let elongatedLeftDot: Bool
    let mouthMode: String
    let slash: Bool
    let badgeChar: String?
}

/// 36x36 (18pt @2x) menyu paneli belgisi — Light va Dark menyu panelida birdek kontrastli.
func renderTrayIcon(_ spec: TraySpec) -> NSBitmapImageRep {
    let size = 36
    let (rep, ctx) = makeContext(width: size, height: size)
    let s = CGFloat(size)

    // Tashqi kontrast halqasi (och va to'q menyu panelida ajralib turishi uchun)
    let outerRect = CGRect(x: 2.0, y: 2.0, width: s - 4.0, height: s - 4.0)
    let radius: CGFloat = 9.0
    let badgePath = drawRoundedRectPath(outerRect, radius: radius)

    // Nozik qora tashqi soya (Light menyu panelida aniq chegara beradi)
    ctx.saveGState()
    ctx.addPath(drawRoundedRectPath(outerRect.insetBy(dx: -0.6, dy: -0.6), radius: radius + 0.6))
    ctx.setStrokeColor(RGBA(hex: 0x000000, alpha: 0.30).cgColor)
    ctx.setLineWidth(1.2)
    ctx.strokePath()
    ctx.restoreGState()

    // Gradient fon
    ctx.saveGState()
    ctx.addPath(badgePath)
    ctx.clip()
    let colors = [RGBA(hex: spec.topHex).cgColor, RGBA(hex: spec.bottomHex).cgColor] as CFArray
    let gradient = CGGradient(
        colorsSpace: CGColorSpaceCreateDeviceRGB(),
        colors: colors,
        locations: [0.0, 1.0]
    )!
    ctx.drawLinearGradient(
        gradient,
        start: CGPoint(x: outerRect.midX, y: outerRect.minY),
        end: CGPoint(x: outerRect.midX, y: outerRect.maxY),
        options: []
    )
    ctx.restoreGState()

    // Ichki yorug' hoshiya (Dark menyu panelida aniq chegara beradi)
    ctx.saveGState()
    ctx.addPath(drawRoundedRectPath(outerRect.insetBy(dx: 0.75, dy: 0.75), radius: radius - 0.75))
    ctx.setStrokeColor(RGBA(hex: spec.ringHex, alpha: spec.ringAlpha).cgColor)
    ctx.setLineWidth(1.5)
    ctx.strokePath()
    ctx.restoreGState()

    // Ö yuzchasi
    let faceSize: CGFloat = 21.0
    let faceBox = CGRect(
        x: (s - faceSize) / 2.0,
        y: (s - faceSize) / 2.0 + 0.5,
        width: faceSize,
        height: faceSize
    )
    drawSmilingOFace(
        in: ctx,
        box: faceBox,
        color: RGBA(hex: spec.fgHex).cgColor,
        elongatedLeftDot: spec.elongatedLeftDot,
        mouthMode: spec.mouthMode
    )

    // O'chirilgan holat uchun nozik diagonal chiziq
    if spec.slash {
        ctx.saveGState()
        ctx.setStrokeColor(RGBA(hex: 0xFFFFFF, alpha: 0.85).cgColor)
        ctx.setLineWidth(2.2)
        ctx.setLineCap(.round)
        ctx.move(to: CGPoint(x: 8.5, y: 27.5))
        ctx.addLine(to: CGPoint(x: 27.5, y: 8.5))
        ctx.strokePath()
        ctx.restoreGState()
    }

    // Ruxsat / xato holati uchun kichik burchak nuqtasi ("!")
    if spec.badgeChar != nil {
        let dotRect = CGRect(x: 23.0, y: 22.0, width: 11.0, height: 11.0)
        ctx.saveGState()
        ctx.setFillColor(RGBA(hex: 0xFFFFFF).cgColor)
        ctx.fillEllipse(in: dotRect)
        ctx.setFillColor(RGBA(hex: spec.bottomHex).cgColor)
        // Undov belgisi chizig'i va nuqtasi
        ctx.fill(CGRect(x: 27.6, y: 24.3, width: 1.8, height: 4.0))
        ctx.fillEllipse(in: CGRect(x: 27.6, y: 29.3, width: 1.8, height: 1.8))
        ctx.restoreGState()
    }

    return rep
}

let scriptURL = URL(fileURLWithPath: CommandLine.arguments[0]).standardizedFileURL
let assetsDir = scriptURL.deletingLastPathComponent()
let fm = FileManager.default

// 1. Multi-resolution iconset -> YangiKlaviyatura.icns
let iconsetDir = assetsDir.appendingPathComponent("YangiKlaviyatura.iconset")
try? fm.removeItem(at: iconsetDir)
try fm.createDirectory(at: iconsetDir, withIntermediateDirectories: true)

let iconEntries: [(String, Int)] = [
    ("icon_16x16.png", 16),
    ("icon_16x16@2x.png", 32),
    ("icon_32x32.png", 32),
    ("icon_32x32@2x.png", 64),
    ("icon_128x128.png", 128),
    ("icon_128x128@2x.png", 256),
    ("icon_256x256.png", 256),
    ("icon_256x256@2x.png", 512),
    ("icon_512x512.png", 512),
    ("icon_512x512@2x.png", 1024),
]

for (name, px) in iconEntries {
    let rep = renderAppIcon(size: px)
    try writePNG(rep, to: iconsetDir.appendingPathComponent(name))
}

let icnsURL = assetsDir.appendingPathComponent("YangiKlaviyatura.icns")
let proc = Process()
proc.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
proc.arguments = ["-c", "icns", iconsetDir.path, "-o", icnsURL.path]
try proc.run()
proc.waitUntilExit()
guard proc.terminationStatus == 0 else {
    fputs("iconutil failed with status \(proc.terminationStatus)\n", stderr)
    exit(1)
}
try? fm.removeItem(at: iconsetDir)
print("Generated \(icnsURL.lastPathComponent)")

// 2. 6 ta Retina tray PNG (36x36 = 18pt @2x)
let traySpecs: [TraySpec] = [
    TraySpec(
        filename: "tray-active.png",
        topHex: 0x0B7A66,
        bottomHex: 0x084F45,
        fgHex: 0xAAF6D8,
        ringHex: 0xAAF6D8,
        ringAlpha: 0.55,
        elongatedLeftDot: false,
        mouthMode: "smile",
        slash: false,
        badgeChar: nil
    ),
    TraySpec(
        filename: "tray-off.png",
        topHex: 0x67757B,
        bottomHex: 0x455055,
        fgHex: 0xE2E8EA,
        ringHex: 0xFFFFFF,
        ringAlpha: 0.40,
        elongatedLeftDot: false,
        mouthMode: "flat",
        slash: true,
        badgeChar: nil
    ),
    TraySpec(
        filename: "tray-old.png",
        topHex: 0x2563EB,
        bottomHex: 0x1D4ED8,
        fgHex: 0xEFF6FF,
        ringHex: 0xBFDBFE,
        ringAlpha: 0.55,
        elongatedLeftDot: true,
        mouthMode: "smile",
        slash: false,
        badgeChar: nil
    ),
    TraySpec(
        filename: "tray-exception.png",
        topHex: 0xEA7B15,
        bottomHex: 0xC2570B,
        fgHex: 0xFFFBEB,
        ringHex: 0xFDE68A,
        ringAlpha: 0.55,
        elongatedLeftDot: false,
        mouthMode: "flat",
        slash: false,
        badgeChar: nil
    ),
    TraySpec(
        filename: "tray-unavailable.png",
        topHex: 0x8B5CF6,
        bottomHex: 0x6D28D9,
        fgHex: 0xF5F3FF,
        ringHex: 0xDDD6FE,
        ringAlpha: 0.55,
        elongatedLeftDot: false,
        mouthMode: "flat",
        slash: false,
        badgeChar: "!"
    ),
    TraySpec(
        filename: "tray-error.png",
        topHex: 0xEF4444,
        bottomHex: 0xB91C1C,
        fgHex: 0xFEF2F2,
        ringHex: 0xFECACA,
        ringAlpha: 0.55,
        elongatedLeftDot: false,
        mouthMode: "frown",
        slash: false,
        badgeChar: "!"
    ),
]

for spec in traySpecs {
    let rep = renderTrayIcon(spec)
    let outURL = assetsDir.appendingPathComponent(spec.filename)
    try writePNG(rep, to: outURL)
    print("Generated \(spec.filename)")
}
