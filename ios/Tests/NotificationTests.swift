import XCTest

#if targetEnvironment(simulator)
  final class NotificationTests: XCTestCase {
    @MainActor
    func testLocalBanner() {
      continueAfterFailure = false
      let app = XCUIApplication()
      let spring = XCUIApplication(bundleIdentifier: "com.apple.springboard")
      app.launchArguments = ["-DemoTest", "-FreshSession", "-alerts", "NO"]
      app.launch()
      func tap(_ name: String) {
        let button = app.buttons[name].firstMatch
        XCTAssertTrue(button.waitForExistence(timeout: 15))
        button.tap()
      }
      tap("Fils et navigation")
      tap("Réglages")
      app.switches["Notifications"].firstMatch.coordinate(
        withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)
      ).tap()
      let allow = spring.alerts.buttons.matching(
        NSPredicate(format: "label IN %@", ["Allow", "Autoriser"])
      ).firstMatch
      if allow.waitForExistence(timeout: 3) { allow.tap() }
      tap("Tester une alerte locale")
      let banner = spring.descendants(matching: .any).matching(
        NSPredicate(format: "label CONTAINS %@", "Test de notification")
      ).firstMatch
      XCTAssertTrue(banner.waitForExistence(timeout: 12), spring.debugDescription)
      banner.tap()
      XCTAssertTrue(app.buttons["Nouvelle mission"].firstMatch.waitForExistence(timeout: 8))
      tap("Fils et navigation")
      tap("Réglages")
      app.switches["Notifications"].firstMatch.coordinate(
        withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)
      ).tap()
    }
  }
#endif
