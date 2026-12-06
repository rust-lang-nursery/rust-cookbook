// ANCHOR: recipe
use anyhow::{Context, Result, bail};
use atspi::proxy::accessible::ObjectRefExt;
use atspi::proxy::proxy_ext::ProxyExt;
use atspi::{AccessibilityConnection, ObjectRefOwned, Role, State, StateSet};
use std::env;

/// Stop after this many objects, in case an application exposes a very large tree.
const MAX_OBJECTS: usize = 5000;

#[tokio::main]
async fn main() -> Result<()> {
    let usage = "usage: fill_form <application> <field> <text> <button>";
    let mut args = env::args().skip(1);
    let app = args.next().context(usage)?;
    let field = args.next().context(usage)?;
    let text = args.next().context(usage)?;
    let button = args.next().context(usage)?;

    let a11y = AccessibilityConnection::new().await?;
    let conn = a11y.connection();
    let app = find_application(&a11y, &app).await?;

    let entry = find_control(&a11y, app.clone(), &field, is_text_field).await?;
    let entry = entry.as_accessible_proxy(conn).await?.proxies().await?;
    let editor = entry.editable_text().await?;
    if !editor.set_text_contents(&text).await? {
        bail!("{field:?} did not accept the text");
    }
    println!("Typed {text:?} into {field:?}");

    let target = find_control(&a11y, app, &button, |role, _| role == Role::Button).await?;
    let target = target.as_accessible_proxy(conn).await?.proxies().await?;
    // A button's first action is "click", the same as pressing it.
    if !target.action().await?.do_action(0).await? {
        bail!("{button:?} could not be pressed");
    }
    println!("Pressed {button:?}");
    Ok(())
}

/// A field the user can type into.
fn is_text_field(role: Role, states: StateSet) -> bool {
    // GTK 4 reports text fields as editable `text` rather than `entry`.
    matches!(role, Role::Entry | Role::Text | Role::PasswordText)
        && states.contains(State::Editable)
}

/// Finds the first control on screen with this accessible name that `is_kind` accepts.
async fn find_control(
    a11y: &AccessibilityConnection,
    root: ObjectRefOwned,
    name: &str,
    is_kind: impl Fn(Role, StateSet) -> bool,
) -> Result<ObjectRefOwned> {
    // Start below the application itself, which is never `Showing`.
    let root = root.as_accessible_proxy(a11y.connection()).await?;
    let mut stack = root.get_children().await?;
    stack.reverse();
    let mut visited = 0;
    while let Some(object) = stack.pop() {
        visited += 1;
        if visited > MAX_OBJECTS {
            break;
        }
        let node = object.as_accessible_proxy(a11y.connection()).await?;
        let states = node.get_state().await?;
        if !states.contains(State::Showing) {
            continue;
        }
        if is_kind(node.get_role().await?, states) && node.name().await? == name {
            return Ok(object);
        }
        stack.extend(node.get_children().await?.into_iter().rev());
    }
    bail!("no control named {name:?} on screen")
}

/// Finds a running application by its accessible name, ignoring case.
async fn find_application(a11y: &AccessibilityConnection, wanted: &str) -> Result<ObjectRefOwned> {
    let root = a11y.root_accessible_on_registry().await?;
    for app in root.get_children().await? {
        let name = app
            .as_accessible_proxy(a11y.connection())
            .await?
            .name()
            .await?;
        if name.eq_ignore_ascii_case(wanted) {
            return Ok(app);
        }
    }
    bail!("no application named {wanted:?} on the accessibility bus")
}
// ANCHOR_END: recipe

#[cfg(test)]
mod tests {
    use super::is_text_field;
    use atspi::{Role, State, StateSet};

    #[test]
    fn types_only_into_editable_fields() {
        let editable = StateSet::new(State::Editable);
        assert!(is_text_field(Role::Entry, editable));
        assert!(is_text_field(Role::Text, editable));
        assert!(!is_text_field(Role::Text, StateSet::empty()));
        assert!(!is_text_field(Role::Button, editable));
    }
}
