import SwiftUI
import VisionKit

struct Scanner: UIViewControllerRepresentable {
  var found: (String) -> Void
  var fail: () -> Void
  func makeCoordinator() -> Reader { Reader(found) }
  final class Reader: NSObject, DataScannerViewControllerDelegate {
    var found: ((String) -> Void)?
    init(_ found: @escaping (String) -> Void) { self.found = found }
    func dataScanner(
      _ scanner: DataScannerViewController, didAdd addedItems: [RecognizedItem],
      allItems: [RecognizedItem]
    ) {
      for item in addedItems {
        if case .barcode(let code) = item, let text = code.payloadStringValue,
          text.hasPrefix("penelope-v1|")
        {
          scanner.stopScanning()
          found?(text)
          found = nil
          return
        }
      }
    }
  }
  func makeUIViewController(context: Context) -> DataScannerViewController {
    let scanner = DataScannerViewController(
      recognizedDataTypes: [.barcode(symbologies: [.qr])], recognizesMultipleItems: false,
      isHighlightingEnabled: true)
    scanner.delegate = context.coordinator
    DispatchQueue.main.async {
      do { try scanner.startScanning() } catch { fail() }
    }
    return scanner
  }
  func updateUIViewController(_ vc: DataScannerViewController, context: Context) {}
  static func dismantleUIViewController(_ vc: DataScannerViewController, coordinator: Reader) {
    vc.stopScanning()
  }
}
