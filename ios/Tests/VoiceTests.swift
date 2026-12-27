import XCTest

final class VoiceTests: XCTestCase {
  @MainActor
  func testInvalidCodeBeforeMicrophonePermission() {
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchArguments = ["-DemoTest", "-FreshSession"]
    app.launch()
    XCTAssertTrue(app.buttons["Envoyer"].firstMatch.waitForExistence(timeout: 15))
    app.buttons["tab-chat"].tap()
    XCTAssertTrue(app.buttons["Conversation vocale"].waitForExistence(timeout: 5))
    app.buttons["Conversation vocale"].tap()
    let field = app.secureTextFields["voice-code"]
    XCTAssertTrue(field.waitForExistence(timeout: 5))
    XCTAssertTrue(app.buttons["scan-mac"].exists)
    XCTAssertFalse(app.buttons["voice-start"].isEnabled)
    field.tap()
    field.typeText("invalide")
    app.buttons["voice-start"].tap()
    XCTAssertTrue(app.staticTexts["Code Mac invalide"].waitForExistence(timeout: 4))
    XCTAssertFalse(app.buttons["Arrêter la conversation"].exists)
  }
}
