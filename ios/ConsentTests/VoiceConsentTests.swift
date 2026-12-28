import XCTest
@testable import Penelope

final class VoiceConsentTests: XCTestCase {
  @MainActor
  func testNoMicrophoneWithoutConsent() async {
    let voice = Duplex()
    var requests = 0
    var challenges = 0
    let ready = Data([0, 0, 0, 1, 82])
    voice.phoneCall.foreground = { true }
    voice.phoneCall.requestMicrophone = { _ in requests += 1 }
    voice.phoneCall.authenticate = { _ in
      challenges += 1
      return false
    }
    voice.begin("invalide")
    voice.receive(ready)
    XCTAssertEqual(voice.status, "Code Mac invalide")
    XCTAssertEqual(challenges, 0)
    XCTAssertEqual(requests, 0)

    voice.begin("localhost|" + Data(repeating: 1, count: 32).base64EncodedString())
    for _ in 0..<100 where voice.phoneCall.challenge != nil {
      try? await Task.sleep(nanoseconds: 10_000_000)
    }
    voice.receive(ready)
    XCTAssertEqual(challenges, 1)
    XCTAssertEqual(voice.status, "Appel annulé")
    XCTAssertFalse(voice.active)
    XCTAssertEqual(requests, 0)

    // Témoin positif du compteur, sans ouverture du microphone.
    voice.active = true
    voice.receive(ready)
    XCTAssertEqual(requests, 1)
  }
}
