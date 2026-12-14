// Genera icono-app.png (1024 px, fondo transparente) a partir de src/assets/logo.svg.
// Uso, desde la raíz del repo: swift src-tauri/icons/fuente/generar-icono.swift
// Después: npm run tauri icon src-tauri/icons/fuente/icono-app.png
import AppKit

let lado: CGFloat = 1024
let raiz = FileManager.default.currentDirectoryPath
guard let logo = NSImage(contentsOfFile: raiz + "/src/assets/logo.svg") else { fatalError("no se pudo leer logo.svg") }

let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(lado), pixelsHigh: Int(lado), bitsPerSample: 8,
                           samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
NSColor.clear.set()
NSRect(x: 0, y: 0, width: lado, height: lado).fill()

// Fondo: cuadrado redondeado de la grilla de íconos de macOS (824 de 1024), con sombra suave.
let fondo = NSBezierPath(roundedRect: NSRect(x: 100, y: 100, width: 824, height: 824), xRadius: 185, yRadius: 185)
NSGraphicsContext.saveGraphicsState()
let sombra = NSShadow()
sombra.shadowColor = NSColor(calibratedRed: 0.06, green: 0.1, blue: 0.25, alpha: 0.18)
sombra.shadowOffset = NSSize(width: 0, height: -10)
sombra.shadowBlurRadius = 24
sombra.set()
NSColor.white.setFill()
fondo.fill()
NSGraphicsContext.restoreGraphicsState()
NSGradient(starting: .white, ending: NSColor(calibratedRed: 0.91, green: 0.95, blue: 1, alpha: 1))!
    .draw(in: fondo, angle: -90)

// Logo centrado: su contenido ocupa 372 de los 400 px del viewBox; se dibuja a ~520 px.
let tamLogo: CGFloat = 560
logo.draw(in: NSRect(x: (lado - tamLogo) / 2, y: (lado - tamLogo) / 2, width: tamLogo, height: tamLogo))

NSGraphicsContext.restoreGraphicsState()
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: raiz + "/src-tauri/icons/fuente/icono-app.png"))
print("icono-app.png generado")
