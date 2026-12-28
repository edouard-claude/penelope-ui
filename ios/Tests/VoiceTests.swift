import XCTest

final class VoiceTests: XCTestCase {
  @MainActor
  func testInvalidCodeBeforeMicrophonePermission() {
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchArguments = ["-DemoTest", "-FreshSession"]
    app.launch()
    let chat = app.buttons["tab-chat"]
    XCTAssertTrue(chat.waitForExistence(timeout: 20), "Onglet Chat")
    chat.tap()
    // Le tout premier démarrage de WebKit sur un simulateur vierge peut être lent.
    XCTAssertTrue(app.buttons["Conversation vocale"].waitForExistence(timeout: 60), "Voix")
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
