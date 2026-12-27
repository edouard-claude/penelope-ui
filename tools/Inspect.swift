// Extraction locale des fichiers du chat. Aucun chargement depuis une URL distante.
import Foundation
import PDFKit
import Vision
import AVFoundation
import ImageIO

func inspect(_ image:CGImage) -> String {
  let text = VNRecognizeTextRequest()
  text.recognitionLevel = .accurate
  text.automaticallyDetectsLanguage = true
  let labels = VNClassifyImageRequest()
  var source=image
  if let canvas=CGContext(data:nil,width:image.width,height:image.height,bitsPerComponent:8,bytesPerRow:0,space:CGColorSpaceCreateDeviceRGB(),bitmapInfo:CGImageAlphaInfo.noneSkipLast.rawValue) {
    let bounds=CGRect(x:0,y:0,width:image.width,height:image.height)
    canvas.setFillColor(gray:1,alpha:1)
    canvas.fill(bounds)
    canvas.draw(image,in:bounds)
    source=canvas.makeImage() ?? image
  }
  try? VNImageRequestHandler(cgImage:source).perform([text,labels])
  let words = (text.results ?? []).compactMap { $0.topCandidates(1).first?.string }.joined(separator:"\n")
  let tags = (labels.results ?? []).filter { $0.confidence > 0.35 }.prefix(7).map(\.identifier)
  return "Indices visuels incertains : " + tags.joined(separator:", ") + "\nOCR : " + words.prefix(6000)
}

func read(_ url:URL) async throws -> String {
  switch url.pathExtension.lowercased() {
  case "pdf":
    guard let pdf = PDFDocument(url:url), !pdf.isLocked else {return "PDF verrouillé ou illisible."}
    var result = "PDF de \(pdf.pageCount) page(s), extrait des premières pages.\n"
    for index in 0..<min(20,pdf.pageCount) {
      guard let page=pdf.page(at:index) else {continue}
      var value=(page.string ?? "").trimmingCharacters(in:.whitespacesAndNewlines)
      if value.isEmpty && index<4 {
        let img=page.thumbnail(of:NSSize(width:1200,height:1600),for:.mediaBox)
        if let cg=img.cgImage(forProposedRect:nil,context:nil,hints:nil){value=inspect(cg)}
      }
      result += "Page \(index+1)\n" + value + "\n"
      if result.utf8.count>18000 {break}
    }
    return result
  case "docx","rtf":
    let type:NSAttributedString.DocumentType = url.pathExtension=="rtf" ? .rtf : .officeOpenXML
    return try NSAttributedString(url:url,options:[.documentType:type],documentAttributes:nil).string
  case "txt","md","json","csv":
    return try String(contentsOf:url,encoding:.utf8)
  case "mp4","mov","m4v":
    let input=try FileHandle(forReadingFrom:url)
    defer {try? input.close()}
    guard let header=try input.read(upToCount:8),header.count==8,
          ["ftyp","moov","mdat","wide","free"].contains(String(decoding:header.suffix(4),as:UTF8.self)) else{return "Format vidéo non pris en charge."}
    let asset=AVURLAsset(url:url)
    let duration=try await asset.load(.duration).seconds
    guard duration.isFinite && duration>0 else{return "Durée illisible."}
    let gen=AVAssetImageGenerator(asset:asset)
    gen.appliesPreferredTrackTransform=true
    gen.requestedTimeToleranceBefore = .zero
    gen.requestedTimeToleranceAfter = .zero
    gen.maximumSize=CGSize(width:1080,height:1080)
    var result="Vidéo de \(duration) s. Échantillon visuel uniquement, sans son.\n"
    for t in [0.05,0.35,0.65,0.95] {
      if let (frame,actual)=try? await gen.image(at:CMTime(seconds:t*duration,preferredTimescale:600)){
        result += "À \(actual.seconds) s : " + inspect(frame) + "\n"
      }
    }
    return result
  default:
    guard let src=CGImageSourceCreateWithURL(url as CFURL,nil),
      let cg=CGImageSourceCreateThumbnailAtIndex(src,0,[
        kCGImageSourceCreateThumbnailFromImageAlways:true,
        kCGImageSourceCreateThumbnailWithTransform:true,
        kCGImageSourceThumbnailMaxPixelSize:1800
      ] as CFDictionary) else{return "Image illisible."}
    return inspect(cg)
  }
}

@main struct Inspect {
  static func main() async throws {
    let url=URL(fileURLWithPath:CommandLine.arguments[1])
    let text=try await read(url)
    print(String(decoding:text.utf8.prefix(18000),as:UTF8.self))
  }
}
