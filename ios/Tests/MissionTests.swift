import XCTest

final class MissionTests: XCTestCase {
  @MainActor
  func testMission() {
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchArguments = ["-DemoTest", "-FreshSession"]
    app.launch()
    let spring = XCUIApplication(bundleIdentifier: "com.apple.springboard")
    if spring.alerts.firstMatch.waitForExistence(timeout: 1) {
      let cancel = spring.alerts.buttons.matching(
        NSPredicate(format: "label IN %@", ["Annuler", "Cancel"])
      ).firstMatch
      if cancel.exists { cancel.tap() }
    }
    func tap(_ title: String) {
      let el = app.buttons[title].firstMatch
      XCTAssertTrue(el.waitForExistence(timeout: 14), app.debugDescription)
      el.tap()
    }
    tap("tab-atelier")
    XCTAssertFalse(app.buttons["Workflows"].firstMatch.exists)
    tap("tab-missions")
    XCTAssertTrue(app.buttons["Ouvrir la conversation"].firstMatch.waitForExistence(timeout: 5))
    XCTAssertFalse(app.buttons["Reprendre"].exists)
    XCTAssertFalse(app.buttons["Lancer"].exists)
    tap("Ouvrir la conversation")
    XCTAssertTrue(app.textViews["Message"].firstMatch.waitForExistence(timeout: 5))
  }
}
