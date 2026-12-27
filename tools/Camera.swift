import AppKit
import Quartz
import AVFoundation

@main struct Camera {
  @MainActor static func main() async {
    let app=NSApplication.shared
    app.setActivationPolicy(.accessory)
    guard await AVCaptureDevice.requestAccess(for:.video) else {exit(2)}
    app.activate(ignoringOtherApps:true)
    guard let picker=IKPictureTaker.pictureTaker() else {exit(3)}
    guard picker.runModal()==NSApplication.ModalResponse.OK.rawValue,
          let image=picker.outputImage(),let tiff=image.tiffRepresentation,
          let bitmap=NSBitmapImageRep(data:tiff),
          let jpg=bitmap.representation(using:.jpeg,properties:[.compressionFactor:0.90]) else{return}
    FileHandle.standardOutput.write(jpg)
  }
}
