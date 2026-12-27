import XCTest

final class LiveTests: XCTestCase {
  @MainActor
  func testMissingRunOpensMissionsWithoutInventingActivity() {
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchArguments = ["-DemoTest", "-FreshSession", "-track", "YES"]
    app.launch()
    XCTAssertTrue(app.buttons["tab-atelier"].waitForExistence(timeout: 12))
    app.buttons["Fils et navigation"].firstMatch.tap()
    app.buttons["Réglages"].firstMatch.tap()
    let count = app.staticTexts["live-count"]
    XCTAssertTrue(count.waitForExistence(timeout: 5), app.debugDescription)
    XCTAssertTrue(count.label.hasSuffix("0"), count.label)
    app.buttons["Fermer"].tap()
    app.open(URL(string: "penelope://run/999")!)
    XCTAssertTrue(app.buttons["Nouvelle mission"].firstMatch.waitForExistence(timeout: 8))
    XCTAssertFalse(app.buttons["Valider"].exists)
  }
}
