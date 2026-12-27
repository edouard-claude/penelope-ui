import XCTest

final class NavigationTests: XCTestCase {
  @MainActor
  func testNavigation() {
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchArguments = ["-DemoTest", "-FreshSession"]
    app.launch()
    func tap(_ title: String) {
      let button = app.buttons[title].firstMatch
      XCTAssertTrue(button.waitForExistence(timeout: 8), title)
      button.tap()
    }
    let menu = "Fils et navigation"
    XCTAssertTrue(app.buttons[menu].firstMatch.waitForExistence(timeout: 12))
    XCTAssertEqual(app.buttons.matching(NSPredicate(format:"identifier BEGINSWITH 'tab-'")).count, 3)
    tap("tab-atelier")
    let shot = XCTAttachment(screenshot:app.screenshot())
    shot.name="Atelier"
    shot.lifetime = .keepAlways
    add(shot)
    tap("Widgets")
    XCTAssertTrue(app.buttons["Créer"].firstMatch.waitForExistence(timeout:5))
    XCTAssertFalse(app.buttons["Consulter avec Face ID"].exists)
    tap("Atelier")
    tap("Mémoire")
    XCTAssertTrue(app.buttons["Nouvelle note"].waitForExistence(timeout: 5))
    tap("tab-atelier")
    tap("Workflows")
    tap("Détails et journal")
    tap("tab-atelier")
    tap("Automatisations")
    XCTAssertTrue(app.buttons["Nouvelle règle"].waitForExistence(timeout: 5))
    tap("tab-missions")
    tap("tab-chat")
    XCTAssertFalse(app.buttons["Détails et journal"].exists)
    tap(menu)
    tap("Réglages")
    tap("Fermer")
    tap("tab-chat")
  }

  @MainActor
  func testComposerAndThreads() {
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchArguments = ["-DemoTest", "-FreshSession"]
    app.launch()
    let menu=app.buttons["Fils et navigation"].firstMatch
    XCTAssertTrue(menu.waitForExistence(timeout:15))
    let field=app.textViews["Message"].firstMatch
    let top = field.frame.minY
    field.tap()
    field.typeText("/mo")
    let item=app.buttons["/model"].firstMatch
    XCTAssertTrue(item.waitForExistence(timeout:5))
    let shot = XCTAttachment(screenshot:app.screenshot())
    shot.name="Commandes"
    shot.lifetime = .keepAlways
    add(shot)
    item.tap()
    XCTAssertEqual(field.value as? String,"/model ")
    app.buttons["Nouveau fil"].firstMatch.tap()
    app.buttons["Nouveau fil"].firstMatch.tap()
    XCTAssertEqual(field.frame.minY,top,accuracy:2)
    menu.tap()
    let actions=app.buttons.matching(NSPredicate(format:"label BEGINSWITH 'Actions du fil'"))
    XCTAssertEqual(actions.count,2)
    app.buttons["Ouvrir le fil Nouveau fil"].firstMatch.press(forDuration:0.7)
    let remove=app.buttons["Supprimer de cet appareil"].firstMatch
    XCTAssertTrue(remove.waitForExistence(timeout:4))
    remove.tap()
    app.buttons["Confirmer la suppression"].firstMatch.tap()
    XCTAssertEqual(actions.count,1)
  }
}
