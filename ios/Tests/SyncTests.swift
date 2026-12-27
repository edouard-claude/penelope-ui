import XCTest

#if targetEnvironment(simulator)
final class SyncTests: XCTestCase {
  @MainActor
  func testConnectedJournal() throws {
    guard ProcessInfo.processInfo.environment["PENELOPE_LIVE_UI"] == "1" else {
      throw XCTSkip("Nécessite un appairage temporaire de test")
    }
    let app = XCUIApplication()
    app.launchArguments = ["-LinkTest","-FreshSession","-DemoTest"]
    app.launch()
    XCTAssertTrue(app.staticTexts["OK"].firstMatch.waitForExistence(timeout:20))
    app.buttons["Missions"].firstMatch.tap()
    XCTAssertTrue(app.staticTexts["Test de transmission"].firstMatch.waitForExistence(timeout:10))
  }
}
#endif
