import AppKit
import CoreImage.CIFilterBuiltins

func qrImage(_ text: String) -> NSImage? {
  let filter = CIFilter.qrCodeGenerator()
  filter.message = Data(text.utf8)
  filter.correctionLevel = "M"
  guard let out = filter.outputImage else { return nil }
  let bitmap = NSCIImageRep(ciImage: out.transformed(by: CGAffineTransform(scaleX: 6, y: 6)))
  let image = NSImage(size: bitmap.size)
  image.addRepresentation(bitmap)
  return image
}
