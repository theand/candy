import AppKit
import ImageIO
import Testing

@testable import CandyKit

private struct Timeout: Error { let what: String }

/// Drives CandyApplication's real close and quit paths. Window-modal sheets do not block,
/// so each test answers the attached alert with `endSheet(_:returnCode:)`.
@Suite(.serialized) @MainActor struct WindowFlowTests {
  private let folder = FileManager.default.temporaryDirectory.appendingPathComponent(
    UUID().uuidString)

  private func copy(_ name: String) throws -> URL {
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    let url = folder.appendingPathComponent(name)
    try FileManager.default.copyItem(at: sampleImageFixture, to: url)
    return url
  }
  /// Editors opened from this test's folder; other suites may create windows concurrently.
  private func editors() -> [EditorWindow] {
    NSApplication.shared.windows.compactMap { $0.windowController as? EditorWindow }.filter {
      $0.session.alive && $0.session.source?.path.hasPrefix(folder.path + "/") == true
    }
  }
  private func editor(for url: URL) async throws -> EditorWindow {
    for _ in 0..<500 {
      if let editor = editors().first(where: { $0.session.source == url }),
        editor.session.state != nil, editor.window?.isVisible == true
      {
        return editor
      }
      try await Task.sleep(for: .milliseconds(10))
    }
    throw Timeout(what: "editor for \(url.lastPathComponent)")
  }
  private func settled(_ session: DocumentSession) async throws {
    for _ in 0..<500 {
      if !session.busy { return }
      try await Task.sleep(for: .milliseconds(10))
    }
    Issue.record("Document operation did not finish")
  }
  private func sheet(_ window: NSWindow) async throws -> NSWindow {
    for _ in 0..<500 {
      if let sheet = window.attachedSheet { return sheet }
      try await Task.sleep(for: .milliseconds(10))
    }
    throw Timeout(what: "sheet")
  }
  private func size(_ url: URL) -> (Int, Int)? {
    guard let source = CGImageSourceCreateWithURL(url as CFURL, nil),
      let image = CGImageSourceCreateImageAtIndex(source, 0, nil)
    else { return nil }
    return (image.width, image.height)
  }
  private func cleanUp() {
    for editor in editors() { editor.close() }
    try? FileManager.default.removeItem(at: folder)
  }

  @Test func savingOnCloseClosesOnlyThatWindowAfterALateOpen() async throws {
    defer { cleanUp() }
    let app = NSApplication.shared
    let delegate = CandyApplication()
    let input = try copy("input.png")
    let late = try copy("late.png")
    let output = folder.appendingPathComponent("saved.png")
    let original = try Data(contentsOf: input)
    delegate.application(app, open: [input])
    let first = try await editor(for: input)
    let window = try #require(first.window)
    // The remote save panel cannot be confirmed in a test: ending it with OK stops the main
    // run loop. Save the first copy directly so the close sheet's Save writes `output`.
    let copied = await withCheckedContinuation { continuation in
      first.session.save(output) { continuation.resume(returning: $0) }
    }
    #expect(copied && first.session.output == output)
    first.session.apply(.rotate(clockwise: true))
    try await settled(first.session)
    #expect(first.session.dirty && first.session.state?.width == 660)

    #expect(!first.windowShouldClose(window))
    let confirmation = try await sheet(window)
    delegate.application(app, open: [late])
    let second = try await editor(for: late)
    window.endSheet(confirmation, returnCode: .alertSecondButtonReturn)
    #expect(window.isVisible && first.session.alive && !first.prompting)
    #expect(first.session.dirty && first.session.state?.width == 660)
    #expect(second.window?.isVisible == true && second.session.state?.width == 1000)
    #expect(editors().count == 2)
    #expect(size(output).map { [$0.0, $0.1] } == [1000, 660])

    #expect(!first.windowShouldClose(window))
    window.endSheet(try await sheet(window), returnCode: .alertFirstButtonReturn)
    for _ in 0..<500 where window.isVisible { try await Task.sleep(for: .milliseconds(10)) }
    #expect(!window.isVisible && !first.session.alive)
    #expect(second.window?.isVisible == true && second.session.alive)
    #expect(editors().map(ObjectIdentifier.init) == [ObjectIdentifier(second)])
    #expect(size(output).map { [$0.0, $0.1] } == [660, 1000])
    #expect(try Data(contentsOf: input) == original)
  }

  @Test func cancelingQuitUnlocksEditorsAndOpensTheQueuedFileOnce() async throws {
    defer { cleanUp() }
    let app = NSApplication.shared
    let delegate = CandyApplication()
    let edited = try copy("edited.png")
    let clean = try copy("clean.png")
    let queued = try copy("queued.png")
    delegate.application(app, open: [edited])
    let modified = try await editor(for: edited)
    delegate.application(app, open: [clean])
    let unmodified = try await editor(for: clean)
    modified.session.apply(.rotate(clockwise: true))
    try await settled(modified.session)
    let window = try #require(modified.window)

    #expect(delegate.applicationShouldTerminate(app) == .terminateLater)
    let confirmation = try await sheet(window)
    delegate.application(app, open: [queued])
    #expect(editors().count == 2)
    #expect(!unmodified.windowShouldClose(try #require(unmodified.window)))
    window.endSheet(confirmation, returnCode: .alertSecondButtonReturn)

    let opened = try await editor(for: queued)
    #expect(editors().count == 3)
    #expect(
      editors().filter { $0.session.source == queued }.map(ObjectIdentifier.init) == [
        ObjectIdentifier(opened)
      ])
    // Both earlier editors accept edits and closing again.
    modified.undo(nil)
    try await settled(modified.session)
    #expect(!modified.session.dirty && modified.session.state?.width == 1000)
    let other = try #require(unmodified.window)
    other.performClose(nil)
    #expect(!other.isVisible && !unmodified.session.alive)
  }
}
