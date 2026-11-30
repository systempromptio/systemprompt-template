//! The phone's route stack: where the main area is, above home. An empty
//! stack is home; the bottom route is the destination the drawer opened,
//! and every route above it is a page pushed from there. System Back pops
//! one route at a time and, with the stack empty, leaves the app.

/// One place in a destination: its root (`page` empty) or a page in it.
/// The text form is `destination` or `destination/page`, the form a
/// notification names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub destination: String,
    pub page: Option<String>,
}

impl Route {
    #[must_use]
    pub fn root(destination: impl Into<String>) -> Self {
        Self {
            destination: destination.into(),
            page: None,
        }
    }

    // Why: an empty destination or page names nothing, so a text that holds
    // one is not a route.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let (destination, page) = match text.split_once('/') {
            Some((destination, page)) => (destination, Some(page)),
            None => (text, None),
        };
        if destination.is_empty() || page.is_some_and(str::is_empty) {
            return None;
        }
        Some(Self {
            destination: destination.to_owned(),
            page: page.map(str::to_owned),
        })
    }
}

/// The routes above home, the top one drawn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouteStack(Vec<Route>);

impl RouteStack {
    #[must_use]
    pub fn top(&self) -> Option<&Route> {
        self.0.last()
    }

    #[must_use]
    pub fn depth(&self) -> usize {
        self.0.len()
    }

    /// The destination the bottom route belongs to: the one the drawer
    /// marks as selected.
    #[must_use]
    pub fn destination(&self) -> Option<&str> {
        self.0.first().map(|route| route.destination.as_str())
    }

    /// Every route above home, bottom first.
    #[must_use]
    pub fn routes(&self) -> &[Route] {
        &self.0
    }

    /// Pushes `route` unless it is already on top.
    pub fn push(&mut self, route: Route) {
        if self.top() != Some(&route) {
            self.0.push(route);
        }
    }

    /// Pops the top route; false when the stack was already home.
    pub fn pop(&mut self) -> bool {
        self.0.pop().is_some()
    }

    /// Opens `route` over its destination's root, whatever was open before,
    /// so Back from a page a notification opened lands on its destination.
    pub fn open(&mut self, route: Route) {
        self.0.clear();
        self.0.push(Route::root(route.destination.clone()));
        if route.page.is_some() {
            self.0.push(route);
        }
    }

    pub fn home(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_reads_its_destination_and_page() {
        assert_eq!(Route::parse("approvals"), Some(Route::root("approvals")));
        assert_eq!(
            Route::parse("approvals/call-1"),
            Some(Route {
                destination: "approvals".to_owned(),
                page: Some("call-1".to_owned()),
            })
        );
        assert_eq!(Route::parse(""), None);
        assert_eq!(Route::parse("/call-1"), None);
        assert_eq!(Route::parse("approvals/"), None);
    }

    #[test]
    fn opening_a_page_puts_its_destination_under_it() {
        let mut stack = RouteStack::default();
        stack.push(Route::root("runs"));
        let page = Route {
            destination: "approvals".to_owned(),
            page: Some("call-1".to_owned()),
        };
        stack.open(page.clone());
        assert_eq!(stack.depth(), 2);
        assert_eq!(stack.top(), Some(&page));
        assert_eq!(stack.destination(), Some("approvals"));
        assert!(stack.pop());
        assert_eq!(stack.top(), Some(&Route::root("approvals")));
        assert!(stack.pop());
        assert!(!stack.pop());
    }

    #[test]
    fn the_same_route_is_not_pushed_twice() {
        let mut stack = RouteStack::default();
        stack.push(Route::root("runs"));
        stack.push(Route::root("runs"));
        assert_eq!(stack.depth(), 1);
    }
}
