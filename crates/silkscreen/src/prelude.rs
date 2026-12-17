//! The names an editor crate uses to declare params, bind controls, and write
//! a [`Binding`], an [`EditorWidget`] or a [`Panel`]:
//!
//! ```
//! use silkscreen::prelude::*;
//! ```
//!
//! Each name is also exported at its home (`silkscreen::model`,
//! `silkscreen::core` or the crate root), so nothing here is the only way to
//! reach it. The prelude leaves out:
//!
//! - engine-side types, which stay in [`bridge`](crate::bridge) (the
//!   engine crate imports only that);
//! - [`tiny_skia`](crate::core::tiny_skia) types, which only drawing code
//!   needs and which have common names (`Color`, `Paint`, `Transform`);
//! - names general enough to collide with a plugin's own: `Size`, `Point`,
//!   `Row`, `Cell`, `Column`, `Folder`, `Place`, `Prompt`, `Update`, `Widget`;
//! - rarely used items, such as the preset store and I/O types, tables and
//!   the random-patch helpers, which have their modules
//!   ([`presets`](crate::presets), [`table`](crate::table),
//!   [`random`](crate::random)).
//!
//! A custom binding that shows a param and resets it on a double click
//! needs nothing else:
//!
//! ```
//! use silkscreen::prelude::*;
//!
//! /// A control that jumps its param to the default on a double click.
//! #[derive(Debug)]
//! struct ResetOnDouble(ParamIndex);
//!
//! impl Binding for ResetOnDouble {
//!     fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
//!         if matches!(event, ControlEvent::Click { count: 2, .. }) {
//!             edit.reset(self.0);
//!         }
//!     }
//!
//!     fn display(&self, model: &Model) -> WidgetState {
//!         WidgetState::value(model.get_normalized(self.0))
//!     }
//!
//!     fn params(&self) -> &[ParamIndex] {
//!         std::slice::from_ref(&self.0)
//!     }
//! }
//! ```
//!
//! A panel or an editor widget also needs `tiny_skia`'s types, to draw:
//!
//! ```
//! use silkscreen::core::tiny_skia::{PixmapMut, Transform};
//! use silkscreen::prelude::*;
//!
//! /// An empty panel that a press closes.
//! struct Blank(Rect);
//!
//! impl Panel for Blank {
//!     fn rect(&self) -> Rect {
//!         self.0
//!     }
//!
//!     fn draw(&self, _canvas: &mut PixmapMut<'_>, _transform: Transform) {}
//!
//!     fn input(&mut self, event: &RawKind, _state: &mut EditorState) -> Reply {
//!         if matches!(event, RawKind::PointerDown { .. }) {
//!             Reply::Close
//!         } else {
//!             Reply::Handled
//!         }
//!     }
//! }
//! ```

// Params and the model.
pub use crate::model::{
    Binding, BindingExt, Described, Dimmed, Edit, Model, Move, ParamIndex, ParamSpec, Taper,
    Travel, UiRequest,
};

// Stock bindings.
pub use crate::model::{
    ActionButton, LearnButton, PanelButton, ParamDropDown, ParamFader, ParamKnob, ParamPick,
    ParamRadio, ParamSelector, ParamToggle, PresetButton, PresetCommand, SyncedKnob, TabButton,
    Unbound,
};

// Controls, events and layout.
pub use crate::core::{
    ControlEvent, ControlId, ControlKind, ControlSpec, Layout, MouseCursor, RawKind, Rect,
    WidgetState,
};

// The editor, its widgets and panels.
pub use crate::{
    Editor, EditorState, EditorWidget, EngineLink, GainReductionBar, GenerationTracker, List,
    MeterSource, Panel, PluginUi, Reply, Theme,
};
