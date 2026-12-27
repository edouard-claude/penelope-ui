import XCTest

#if targetEnvironment(simulator)
final class SlashTests: XCTestCase {
  @MainActor
  func testTitleAndCommands() {
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchArguments = ["-DemoTest","-FreshSession"]
    app.launch()
    let input = app.textViews["Message"].firstMatch
    XCTAssertTrue(input.waitForExistence(timeout: 15))
    input.tap()
    input.typeText("/t")
    let suggestion = app.buttons["/title"].firstMatch
    XCTAssertTrue(suggestion.waitForExistence(timeout: 5))
    suggestion.tap()
    XCTAssertEqual(input.value as? String, "/title ")
    input.typeText("Voyage au Japon")
    app.buttons["Envoyer"].firstMatch.tap()
    XCTAssertTrue(app.staticTexts["Voyage au Japon"].firstMatch.waitForExistence(timeout: 6))
    XCTAssertFalse(app.buttons["Continuer"].exists)
    for name in ["/status","/contexte","/context","/usage turn","/mode","/budget"] {
      input.tap()
      input.typeText(name)
      app.buttons["Envoyer"].firstMatch.tap()
      let hide = app.buttons["Masquer le résultat"].firstMatch
      XCTAssertTrue(hide.waitForExistence(timeout: 6))
      XCTAssertFalse(app.buttons["Continuer"].exists)
      XCTAssertTrue(app.buttons["Vérifier l’accès"].firstMatch.waitForExistence(timeout: 5))
      hide.tap()
    }
    app.buttons["Fils et navigation"].firstMatch.tap()
    XCTAssertTrue(app.buttons["Ouvrir le fil Voyage au Japon"].firstMatch.waitForExistence(timeout: 6))
  }
}
#endif
