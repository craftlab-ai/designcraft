use designcraft_canvas::{CanvasProject, DeviceKind, UiNodeKind};
use designcraft_engine::{Command, Engine};

#[test]
fn screen_and_node_undo_redo_works() {
    let mut engine = Engine::new(CanvasProject::new("app-flow"));
    let screen_id = engine
        .execute(Command::AddScreen {
            name: "Home".into(),
            device: DeviceKind::Mobile,
            x: 0.0,
            y: 0.0,
        })
        .expect("add screen succeeds")
        .expect("screen id returned");

    engine
        .execute(Command::AddNode {
            screen_id,
            kind: UiNodeKind::Header {
                title: "Welcome".into(),
            },
        })
        .expect("add node succeeds");

    assert_eq!(engine.project().screens.len(), 1);
    assert_eq!(engine.project().screens[0].nodes.len(), 1);

    engine.undo().expect("undo node succeeds");
    assert!(engine.project().screens[0].nodes.is_empty());

    engine.redo().expect("redo node succeeds");
    assert_eq!(engine.project().screens[0].nodes.len(), 1);
}
