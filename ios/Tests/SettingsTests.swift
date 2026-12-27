import XCTest
final class SettingsTests:XCTestCase {
  @MainActor func testMacSettings() {
    continueAfterFailure=false
    let app=XCUIApplication()
    app.launchArguments=["-DemoTest","-FreshSession"]
    app.launch()
    func tap(_ title:String) {
      let button=app.buttons[title].firstMatch
      XCTAssertTrue(button.waitForExistence(timeout:12),title)
      button.tap()
    }
    tap("Fils et navigation")
    tap("Réglages")
    let control = app.buttons["Piloter le Mac"]
    XCTAssertTrue(control.waitForExistence(timeout:5))
    XCTAssertFalse(control.isEnabled)
    tap("Fermer")
    let route = app.buttons.matching(NSPredicate(format:"label ENDSWITH 'Moteur et secours'")).firstMatch
    XCTAssertTrue(route.waitForExistence(timeout:8))
    XCTAssertFalse(route.label.contains("OpenRouter"))
    route.tap()
    let filter=app.textFields["Rechercher un modèle"].firstMatch
    XCTAssertTrue(filter.waitForExistence(timeout:8))
    filter.tap()
    filter.typeText("deepseek")
    XCTAssertTrue(app.descendants(matching:.any).matching(NSPredicate(format:"label CONTAINS[c] 'deepseek/'")).firstMatch.waitForExistence(timeout:6))
  }
}
