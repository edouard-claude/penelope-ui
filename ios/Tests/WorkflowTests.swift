import XCTest

final class WorkflowTests: XCTestCase {
  @MainActor
  func testWorkflow() {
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
    tap("Workflows")
    tap("Nouveau")
    tap("Étape")
    XCTAssertTrue(app.buttons["Détails et journal"].firstMatch.waitForExistence(timeout: 5))
    XCTAssertFalse(app.buttons["Reprendre"].exists)
  }
}
