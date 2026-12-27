import XCTest

#if targetEnvironment(simulator)
final class AttachmentTests: XCTestCase {
  @MainActor func testComposer() {
    continueAfterFailure = false
    let app=XCUIApplication()
    app.launchArguments=["-DemoTest","-FreshSession"]
    app.launch()
    let add=app.buttons["Ajouter au message"].firstMatch
    XCTAssertTrue(add.waitForExistence(timeout:15))
    XCTAssertTrue(app.buttons["Serveurs MCP connectés"].exists)
    app.buttons["Serveurs MCP connectés"].firstMatch.tap()
    XCTAssertTrue(app.buttons["Ajouter un serveur MCP"].firstMatch.waitForExistence(timeout:5))
    let title=app.staticTexts["Serveurs MCP · Mac"].firstMatch
    let plus=app.buttons["Ajouter un serveur MCP"].firstMatch
    let screen=XCTAttachment(screenshot:app.screenshot())
    screen.name="Menu MCP"
    screen.lifetime = .keepAlways
    self.add(screen)
    XCTAssertTrue(title.exists)
    XCTAssertLessThanOrEqual(title.frame.height, 44, "Le titre MCP est comprimé")
    XCTAssertGreaterThanOrEqual(plus.frame.width,44)
    XCTAssertLessThanOrEqual(plus.frame.width,50)
    XCTAssertLessThanOrEqual(title.frame.maxX,plus.frame.minX+1)
    XCTAssertLessThanOrEqual(plus.frame.maxX,app.frame.maxX)
    app.buttons["Fermer"].firstMatch.tap()
    add.tap()
    for item in ["Prendre une photo","Photos et vidéos","Fichiers et PDF","Insérer une note"] {
      XCTAssertTrue(app.descendants(matching:.any).matching(NSPredicate(format:"label CONTAINS %@",item)).firstMatch.waitForExistence(timeout:5),item)
    }
    app.buttons["Insérer une note"].firstMatch.tap()
    XCTAssertTrue(app.buttons["Fermer"].firstMatch.waitForExistence(timeout:5))
  }
}
#endif
