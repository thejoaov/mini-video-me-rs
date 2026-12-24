//! Where the window is, and where it goes next.

use serde_json::Value;

use crate::{
    Host,
    displays::{Display, matching, nearest},
};

/// A rectangle in logical pixels, measured from the top left of the primary monitor.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Initial,
    Large,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    TopLeft,
    TopRight,
    BottomRight,
    BottomLeft,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Movement {
    Up,
    Down,
    Left,
    Right,
}

impl Edge {
    /// The corner reached by moving from this one; the same corner when already at that side.
    pub fn after(self, movement: Movement) -> Self {
        use Edge::{BottomLeft, BottomRight, TopLeft, TopRight};

        match (movement, self) {
            (Movement::Up, BottomLeft) => TopLeft,
            (Movement::Up, BottomRight) => TopRight,
            (Movement::Down, TopLeft) => BottomLeft,
            (Movement::Down, TopRight) => BottomRight,
            (Movement::Left, TopRight) => TopLeft,
            (Movement::Left, BottomRight) => BottomLeft,
            (Movement::Right, TopLeft) => TopRight,
            (Movement::Right, BottomLeft) => BottomRight,
            (_, edge) => edge,
        }
    }
}

/// The gap between the window and the edges of the monitor.
const PADDING: f64 = 24.0;

#[derive(Debug)]
pub struct ScreenModule {
    size: Size,
    edge: Edge,
    display: u32,
    is_visible: bool,
    initial: (f64, f64),
    large: (f64, f64),
    /// Where the window was when it last left each size.
    initial_position: (f64, f64),
    large_position: (f64, f64),
    current: (f64, f64),
}

impl ScreenModule {
    /// `sizes` is the `screen` preference.
    pub fn new(host: &mut impl Host, sizes: &Value) -> Self {
        let bounds = host.bounds();
        let position = (bounds.x, bounds.y);
        let size = |name: &str| {
            let side = |side: &str| sizes[name][side].as_f64().unwrap_or_default();
            (side("width"), side("height"))
        };

        Self {
            size: Size::Initial,
            edge: Edge::BottomRight,
            display: matching(&host.displays(), bounds).map_or(0, |it| it.id),
            is_visible: true,
            initial: size("initial"),
            large: size("large"),
            initial_position: position,
            large_position: position,
            current: position,
        }
    }

    pub fn size(&self) -> Size {
        self.size
    }

    pub fn edge(&self) -> Edge {
        self.edge
    }

    pub fn display(&self) -> u32 {
        self.display
    }

    fn size_in_pixels(&self) -> (f64, f64) {
        match self.size {
            Size::Initial => self.initial,
            Size::Large => self.large,
        }
    }

    pub fn set_size(&mut self, host: &mut impl Host, size: Size) {
        if self.size == size {
            return;
        }
        self.size = size;

        // The original files the last known position under the size it is changing *to*. That is
        // what sends the window back to where it was two changes ago.
        let slot = match size {
            Size::Initial => &mut self.initial_position,
            Size::Large => &mut self.large_position,
        };
        *slot = self.current;
        let (x, y) = *slot;

        let bounds = host.bounds();
        self.current = (bounds.x, bounds.y);

        let (width, height) = self.size_in_pixels();
        host.set_maximum_size(width, height);
        host.set_bounds(Bounds {
            x,
            y,
            width,
            height,
        });
    }

    pub fn toggle_size(&mut self, host: &mut impl Host) {
        let size = match self.size {
            Size::Initial => Size::Large,
            Size::Large => Size::Initial,
        };
        self.set_size(host, size);
    }

    pub fn move_to_edge(&mut self, host: &mut impl Host, edge: Edge) {
        self.edge = edge;

        let window = host.bounds();
        let displays = host.displays();
        let Some(Display { bounds: area, .. }) = nearest(&displays, window.x, window.y) else {
            return;
        };

        let (width, height) = self.size_in_pixels();
        let left = area.x + PADDING;
        let top = area.y + PADDING;
        let right = area.x + (area.width - width - PADDING);
        let bottom = area.y + (area.height - height - PADDING);

        let (x, y) = match edge {
            Edge::TopLeft => (left, top),
            Edge::TopRight => (right, top),
            Edge::BottomRight => (right, bottom),
            Edge::BottomLeft => (left, bottom),
        };
        host.set_bounds(Bounds { x, y, ..window });
    }

    pub fn move_by(&mut self, host: &mut impl Host, movement: Movement) {
        self.move_to_edge(host, self.edge.after(movement));
    }

    pub fn move_to_display(&mut self, host: &mut impl Host, id: u32) {
        let Some(display) = host.displays().into_iter().find(|it| it.id == id) else {
            return;
        };
        self.display = id;

        host.set_position(display.work_area.x, display.work_area.y);
        self.move_to_edge(host, self.edge);
    }

    /// Notices when the window was dragged to another monitor. Says whether it was.
    pub fn follow_window(&mut self, host: &mut impl Host) -> bool {
        let window = host.bounds();
        let displays = host.displays();

        match nearest(&displays, window.x, window.y) {
            Some(display) if display.id != self.display => {
                self.display = display.id;
                true
            }
            _ => false,
        }
    }

    pub fn toggle_visibility(&mut self, host: &mut impl Host) {
        self.is_visible = !self.is_visible;
        host.set_visible(self.is_visible);
    }
}
