use gpui::{
    App, Bounds, Div, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels,
    Role, Stateful, Window,
    accesskit::{Action, Node},
};

// GPUI's Div exposes roles and labels but not the disabled and busy flags.
// Preserve its ID, focus, and input handling when adding those flags.
pub(super) struct ButtonElement {
    inner: Stateful<Div>,
    disabled: bool,
    loading: bool,
}

impl ButtonElement {
    pub(super) fn new(inner: Stateful<Div>, disabled: bool, loading: bool) -> Self {
        Self {
            inner,
            disabled,
            loading,
        }
    }
}

impl Element for ButtonElement {
    type RequestLayoutState = <Stateful<Div> as Element>::RequestLayoutState;
    type PrepaintState = <Stateful<Div> as Element>::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        self.inner.id()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.inner.source_location()
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.inner.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.inner
            .prepaint(id, inspector_id, bounds, layout, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner
            .paint(id, inspector_id, bounds, layout, prepaint, window, cx);
    }

    fn a11y_role(&self) -> Option<Role> {
        Some(Role::Button)
    }

    fn write_a11y_info(&self, node: &mut Node) {
        self.inner.write_a11y_info(node);
        if self.disabled || self.loading {
            node.set_disabled();
            // The no-op click listener still handles release cleanup, but is not a press action.
            node.remove_action(Action::Click);
        }
        if self.loading {
            node.set_busy();
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{InteractiveElement, StatefulInteractiveElement, div};

    use super::*;

    #[test]
    fn unavailable_buttons_do_not_expose_a_press_action() {
        for (disabled, loading) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut div = div().id("button").on_click(|_, _, _| {});
            if !disabled {
                div = div.focusable();
            }
            let element = ButtonElement::new(div, disabled, loading);
            let mut node = Node::new(Role::Button);
            element.write_a11y_info(&mut node);
            assert_eq!(node.supports_action(Action::Click), !disabled && !loading);
            assert_eq!(node.supports_action(Action::Focus), !disabled);
            assert_eq!(node.is_disabled(), disabled || loading);
            assert_eq!(node.is_busy(), loading);
        }
    }
}
