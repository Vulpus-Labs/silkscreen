//! Bindings: per-control interaction logic ([design/model.md]).
//!
//! A binding turns "this was clicked" into "this was changed". It holds the
//! interaction logic (sensitivity, fine adjustment, reset); widgets only
//! draw.
//!
//! [design/model.md]: https://github.com/Vulpus-Labs/silkscreen/blob/main/design/model.md

use silkscreen_core::{
    ControlEvent, ControlKind, ControlSpec, FaderGeometry, Layout, MouseButton, MouseCursor,
    WidgetState,
};

use crate::model::{Edit, Model};
use crate::param::{ParamIndex, ParamKind, ParamSpec};

pub trait Binding {
    /// React to an event on the bound control by editing the model.
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>);

    /// What the control's widget should show. The view fills in the
    /// interaction flags.
    fn display(&self, model: &Model) -> WidgetState;

    /// Params whose changes alter [`display`](Self::display), so the view
    /// knows when to redraw the control.
    fn params(&self) -> &[ParamIndex];

    /// What a tooltip says for the control, overriding the default (its
    /// first param's name and value). For bindings whose control stands
    /// for more than one param, or none.
    fn describe(&self, model: &Model) -> Option<String> {
        let _ = model;
        None
    }

    /// The mouse cursor over this control, when it isn't its kind's
    /// ([`ControlKind::cursor`]): an LCD's handle, say, on a canvas that's
    /// otherwise only a picture. Read after each input event.
    fn cursor(&self) -> Option<MouseCursor> {
        None
    }

    /// Attach to `control`, once, when the editor state is built: check
    /// that this binding suits the control and the params it names
    /// ([design/model.md]), and keep whatever geometry it needs (e.g. a
    /// fader's track). An `Err` panics there, naming the control, so
    /// explain the mismatch and the fix. Custom bindings accept anything
    /// by default.
    ///
    /// [design/model.md]: https://github.com/Vulpus-Labs/silkscreen/blob/main/design/model.md
    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        layout: &Layout,
    ) -> Result<(), String> {
        let _ = (control, specs, layout);
        Ok(())
    }
}

/// A boxed binding is a binding, so a plugin can build its bindings as
/// `Box<dyn Binding>` and still wrap them ([`BindingExt::dimmed_when`]).
impl<B: Binding + ?Sized> Binding for Box<B> {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        (**self).on_event(event, edit);
    }

    fn display(&self, model: &Model) -> WidgetState {
        (**self).display(model)
    }

    fn params(&self) -> &[ParamIndex] {
        (**self).params()
    }

    fn describe(&self, model: &Model) -> Option<String> {
        (**self).describe(model)
    }

    fn cursor(&self) -> Option<MouseCursor> {
        (**self).cursor()
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        layout: &Layout,
    ) -> Result<(), String> {
        (**self).attach(control, specs, layout)
    }
}

/// What a [`Described`] binding's tooltip says.
pub type Describe = fn(&Model) -> Option<String>;

/// Ways to adapt any binding.
pub trait BindingExt: Binding + Sized {
    /// This binding, its tooltip and drag readout said by `describe`
    /// (`None` falls back to the default, its first param's name and
    /// value). For a control whose readout depends on other params, as
    /// a fader showing an interval under the tuning switch.
    fn describe_with(self, describe: Describe) -> Described<Self> {
        Described {
            inner: self,
            describe,
        }
    }

    /// This binding, its control dimmed while `dimmed` holds: drawn
    /// faded, still operable. `inputs` are the params `dimmed`
    /// reads, so the control repaints when any changes. For a control
    /// that does nothing in the current patch, as a legato switch in Poly
    /// mode.
    ///
    fn dimmed_when<F>(self, inputs: &[ParamIndex], dimmed: F) -> Dimmed<Self, F>
    where
        F: Fn(&Model) -> bool,
    {
        let mut params = self.params().to_vec();
        for &p in inputs {
            if !params.contains(&p) {
                params.push(p);
            }
        }
        Dimmed {
            inner: self,
            params,
            when: dimmed,
        }
    }
}

impl<B: Binding> BindingExt for B {}

/// A binding whose control dims while a predicate over the model holds
/// ([`BindingExt::dimmed_when`]).
pub struct Dimmed<B, F> {
    inner: B,
    /// The inner binding's params, then the predicate's other inputs.
    params: Vec<ParamIndex>,
    when: F,
}

impl<B: std::fmt::Debug, F> std::fmt::Debug for Dimmed<B, F> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Dimmed")
            .field("inner", &self.inner)
            .field("params", &self.params)
            .finish_non_exhaustive()
    }
}

impl<B: Binding, F: Fn(&Model) -> bool> Binding for Dimmed<B, F> {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        self.inner.on_event(event, edit);
    }

    fn display(&self, model: &Model) -> WidgetState {
        let mut s = self.inner.display(model);
        s.dimmed = (self.when)(model);
        s
    }

    fn params(&self) -> &[ParamIndex] {
        &self.params
    }

    fn describe(&self, model: &Model) -> Option<String> {
        self.inner.describe(model)
    }

    fn cursor(&self) -> Option<MouseCursor> {
        self.inner.cursor()
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        layout: &Layout,
    ) -> Result<(), String> {
        self.inner.attach(control, specs, layout)
    }
}

/// A binding whose tooltip comes from a function ([`BindingExt::describe_with`]).
#[derive(Clone, Debug)]
pub struct Described<B> {
    inner: B,
    describe: Describe,
}

impl<B: Binding> Binding for Described<B> {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        self.inner.on_event(event, edit);
    }

    fn display(&self, model: &Model) -> WidgetState {
        self.inner.display(model)
    }

    fn params(&self) -> &[ParamIndex] {
        self.inner.params()
    }

    fn describe(&self, model: &Model) -> Option<String> {
        (self.describe)(model).or_else(|| self.inner.describe(model))
    }

    fn cursor(&self) -> Option<MouseCursor> {
        self.inner.cursor()
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        layout: &Layout,
    ) -> Result<(), String> {
        self.inner.attach(control, specs, layout)
    }
}

/// A button that opens the plugin's panel for its control
/// (`UiRequest::Panel`, which `EditorState::set_panel` answers). Its
/// lamp lights while `lit` holds, repainting when any of `params`
/// changes. Give it a tooltip with [`BindingExt::describe_with`].
#[derive(Clone, Debug)]
pub struct PanelButton {
    params: &'static [ParamIndex],
    lit: fn(&Model) -> bool,
    control: Option<silkscreen_core::ControlId>,
}

impl PanelButton {
    /// Lit while `lit` holds; `params` are what `lit` reads.
    pub fn new(params: &'static [ParamIndex], lit: fn(&Model) -> bool) -> Self {
        Self {
            params,
            lit,
            control: None,
        }
    }
}

impl Binding for PanelButton {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        if let (ControlEvent::Click { .. }, Some(control)) = (event, self.control) {
            edit.request(crate::model::UiRequest::Panel { control });
        }
    }

    fn display(&self, model: &Model) -> WidgetState {
        WidgetState::value(if (self.lit)(model) { 1.0 } else { 0.0 })
    }

    fn params(&self) -> &[ParamIndex] {
        self.params
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        _specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        if !matches!(control.kind, ControlKind::Button | ControlKind::Action) {
            return Err(format!(
                "is a {} but is bound with PanelButton, which opens a panel from a button or action. Make it button.<name> or action.<name>",
                control.kind.as_str()
            ));
        }
        self.control = Some(control.id);
        Ok(())
    }
}

/// A tempo-synced time knob: a free time param running free, and with
/// a sync switch on, a division of the tempo. Both params stay as they
/// are, each automatable; the knob drives whichever the switch selects.
/// Synced, its travel steps through the divisions shortest to longest,
/// so clockwise is always longer, whatever order the division param
/// lists them in.
#[derive(Debug, Clone)]
pub struct SyncedKnob {
    time: ParamKnob,
    /// The time first, so the readout running free is the time's.
    params: [ParamIndex; 3],
    /// Division indices, shortest to longest.
    order: Vec<usize>,
    /// Synced: the knob's handling, one step per division.
    travel: Travel,
}

impl SyncedKnob {
    /// The knob over `time`, `division` (a stepped param whose position
    /// `i` lasts `lengths[i]`, in any unit) and `sync` (a toggle).
    pub fn new(time: ParamIndex, division: ParamIndex, sync: ParamIndex, lengths: &[f32]) -> Self {
        let mut order: Vec<usize> = (0..lengths.len()).collect();
        order.sort_by(|a, b| lengths[*a].total_cmp(&lengths[*b]));
        let mut travel = Travel::knob();
        travel.steps = u16::try_from(order.len()).unwrap_or(u16::MAX);
        Self {
            time: ParamKnob::new(time),
            params: [time, division, sync],
            order,
            travel,
        }
    }

    /// Division indices, shortest to longest: the knob's travel synced.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    fn division(&self) -> ParamIndex {
        self.params[1]
    }

    fn synced(sync: f32) -> bool {
        sync >= 0.5
    }

    fn last(&self) -> usize {
        self.order.len().saturating_sub(1)
    }

    /// Division `index`'s place in the order, 0..1.
    fn position(&self, index: f32) -> f32 {
        let index = (index.round().max(0.0) as usize).min(self.last());
        let rank = self.order.iter().position(|&d| d == index).unwrap_or(0);
        rank as f32 / self.last().max(1) as f32
    }

    /// The division at `position` (0..1) along the order.
    fn division_at(&self, position: f32) -> f32 {
        let rank = (position.clamp(0.0, 1.0) * self.last() as f32).round() as usize;
        self.order[rank] as f32
    }
}

impl Binding for SyncedKnob {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        // A drag stays with the param it began on, whatever the sync
        // switch does meanwhile (automation), so its gesture closes.
        let synced = Self::synced(edit.get(self.params[2]));
        if self.time.dragging() || (!synced && !self.travel.dragging()) {
            self.time.on_event(event, edit);
            return;
        }
        let p = self.division();
        match self.travel.on_event(event, self.position(edit.get(p))) {
            Some(Move::Begin) => edit.begin(p),
            Some(Move::Set(position)) => edit.set(p, self.division_at(position)),
            Some(Move::End) => edit.end(p),
            Some(Move::Commit(position)) => edit.commit(p, self.division_at(position)),
            Some(Move::Reset) => edit.reset(p),
            None => {}
        }
    }

    fn display(&self, model: &Model) -> WidgetState {
        if Self::synced(model.get(self.params[2])) {
            WidgetState::value(self.position(model.get(self.division())))
        } else {
            self.time.display(model)
        }
    }

    fn params(&self) -> &[ParamIndex] {
        &self.params
    }

    /// Synced, the division by name ("Delay Division  1/8."); running
    /// free, the time's own readout.
    fn describe(&self, model: &Model) -> Option<String> {
        Self::synced(model.get(self.params[2])).then(|| {
            let spec = &model.specs()[self.division().index()];
            format!("{}  {}", spec.name, spec.format(model.get(self.division())))
        })
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        layout: &Layout,
    ) -> Result<(), String> {
        let division = spec_of(specs, self.division())?;
        if self.order.is_empty() || !division.kind.is_discrete() {
            return Err(format!(
                "is bound with SyncedKnob over {}, which must be a stepped param with at least one division, given one length each",
                division.name
            ));
        }
        if division.position_labels().len() != self.order.len() {
            return Err(format!(
                "is bound with SyncedKnob over {}, which has {} positions but {} lengths were given. Give one length per division",
                division.name,
                division.position_labels().len(),
                self.order.len()
            ));
        }
        self.time.attach(control, specs, layout)
    }
}

/// The spec for `param`, or an error saying the index is out of range.
pub fn spec_of(specs: &[ParamSpec], param: ParamIndex) -> Result<&ParamSpec, String> {
    specs.get(param.index()).ok_or_else(|| {
        format!(
            "is bound to param {} but the param table has only {} entries",
            param.0,
            specs.len()
        )
    })
}

/// The handling of a knob or fader, apart from what its position means:
/// drag, fine drag, click on a fader's track to jump, the wheel and reset
/// ([design/model.md]). [`ParamKnob`] and [`ParamFader`] are built on it;
/// a custom binding uses it to change only what a position means, as a
/// knob that lands on notes or a fader that pushes a second param.
///
/// A position is a place along the travel, 0 at the bottom to 1 at the
/// top. The binding passes each event to [`on_event`](Self::on_event)
/// with the position its control stands at, and does what the returned
/// [`Move`] asks. Each `Move` names the [`Edit`] method that a binding of
/// one param calls for it:
///
/// | Input | `Move` |
/// |---|---|
/// | Drag start | [`Begin`](Move::Begin) |
/// | Drag, by [`drag_px`](Self::drag_px) (a knob) or the track (a fader) for the whole travel, × [`fine`](Self::fine) with Shift | [`Set`](Move::Set) |
/// | Drag end | [`End`](Move::End) |
/// | Click on a fader's track, off the cap | [`Commit`](Move::Commit) of the position clicked |
/// | Wheel | [`Commit`](Move::Commit), [`wheel_step`](Self::wheel_step) per line (× fine with Shift), or with [`steps`](Self::steps) one step an event |
/// | Double-click, or Cmd-click | [`Reset`](Move::Reset) |
///
/// A drag carries its own position from event to event, so switching
/// Shift mid-drag doesn't jump, and a drag pushed past either end turns
/// back at once. A binding that stops short of the position a `Set` asks
/// for, at a limit of its own, answers with [`hold`](Self::hold).
///
/// A knob that lands on whole decibels:
///
/// ```
/// use silkscreen_core::{ControlEvent, ControlId, Modifiers, Point, Vec2, WidgetState};
/// use silkscreen_model::{Binding, Controller, Edit, Model, Move, ParamIndex, ParamSpec, Travel};
///
/// #[derive(Debug)]
/// struct WholeDb {
///     gain: [ParamIndex; 1],
///     travel: Travel,
/// }
///
/// impl WholeDb {
///     fn new(gain: ParamIndex, decibels: u16) -> Self {
///         let mut travel = Travel::knob();
///         travel.steps = decibels + 1; // the wheel: a decibel at a time
///         Self { gain: [gain], travel }
///     }
/// }
///
/// impl Binding for WholeDb {
///     fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
///         let [p] = self.gain;
///         let spec = edit.model().spec(p);
///         let db = |position: f32| spec.denormalize(position).round();
///         match self.travel.on_event(event, edit.get_normalized(p)) {
///             Some(Move::Begin) => edit.begin(p),
///             // Not answered with `hold`: the drag goes on from the
///             // position asked, so a slow one still reaches the next dB.
///             Some(Move::Set(position)) => edit.set(p, db(position)),
///             Some(Move::End) => edit.end(p),
///             Some(Move::Commit(position)) => edit.commit(p, db(position)),
///             Some(Move::Reset) => edit.reset(p),
///             None => {}
///         }
///     }
///
///     fn display(&self, model: &Model) -> WidgetState {
///         WidgetState::value(model.get_normalized(self.gain[0]))
///     }
///
///     fn params(&self) -> &[ParamIndex] {
///         &self.gain
///     }
/// }
///
/// static SPECS: [ParamSpec; 1] = [ParamSpec::new("Gain", -60.0, 12.0, 0.0)];
/// let knob = ControlId(0);
/// let mut model = Model::new(&SPECS);
/// let mut controller = Controller::new(vec![Box::new(WholeDb::new(ParamIndex(0), 72)) as Box<dyn Binding>]);
/// let (pos, mods) = (Point::new(0.0, 0.0), Modifiers::NONE);
/// controller.handle_control(&mut model, knob, &ControlEvent::DragStart { pos, mods });
/// // Ten moves of a pixel, each 0.36 dB: whole decibels all the way.
/// for _ in 0..10 {
///     let delta = Vec2::new(0.0, -1.0);
///     controller.handle_control(&mut model, knob, &ControlEvent::Drag { delta, pos, mods });
///     assert_eq!(model.get(ParamIndex(0)).fract(), 0.0);
/// }
/// controller.handle_control(&mut model, knob, &ControlEvent::DragEnd { over: None, mods });
/// assert_eq!(model.get(ParamIndex(0)), 4.0);
/// ```
///
/// [design/model.md]: https://github.com/Vulpus-Labs/silkscreen/blob/main/design/model.md
#[derive(Clone, Debug)]
pub struct Travel {
    /// A knob's pixels of vertical drag for the whole travel. Default
    /// 200. A fader's drag follows its track instead.
    pub drag_px: f32,
    /// Sensitivity multiplier while Shift is held. Default 0.1.
    pub fine: f32,
    /// Change in position per wheel line. Default 0.01.
    pub wheel_step: f32,
    /// Positions along the travel, for a stepped control: with 2 or
    /// more, each wheel event moves one step, however many lines it
    /// scrolls and Shift or not. Default 0, continuous.
    pub steps: u16,
    fader: bool,
    /// A fader's track, from [`attach`](Self::attach).
    track: Option<FaderGeometry>,
    /// The position during a drag, kept apart from the model's value so
    /// it doesn't pick up rounding or snapping from the binding.
    drag: Option<f32>,
    /// Where a press on the track (not the cap) would jump to, if it
    /// becomes a click.
    jump: Option<f32>,
}

/// What a [`Travel`] asks its binding to do for one event. Each names the
/// [`Edit`] method that a binding of one param calls for it, with the
/// position mapped to a value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    /// A drag began: open the gestures it may change
    /// ([`Edit::begin`]).
    Begin,
    /// During a drag, go to this position ([`Edit::set`]). If the binding
    /// stops short of it, at a limit of its own, it answers with
    /// [`Travel::hold`].
    Set(f32),
    /// The drag ended: close what it opened ([`Edit::end`]).
    End,
    /// One complete change to this position, from a click on a fader's
    /// track or a wheel line ([`Edit::commit`]). It may come during a
    /// drag, from the wheel, and must leave the drag's gestures open, as
    /// `commit` does.
    Commit(f32),
    /// A double-click or Cmd-click: reset, as one complete change
    /// ([`Edit::reset`]). The binding decides what reset means.
    Reset,
}

impl Travel {
    /// A knob's handling: a vertical drag of [`drag_px`](Self::drag_px)
    /// for the whole travel.
    pub fn knob() -> Self {
        Self {
            drag_px: 200.0,
            fine: 0.1,
            wheel_step: 0.01,
            steps: 0,
            fader: false,
            track: None,
            drag: None,
            jump: None,
        }
    }

    /// A fader's handling: the drag moves 1:1 with the cap, and a click on
    /// the track jumps there. It needs its track, from
    /// [`attach`](Self::attach); until then drags and clicks do nothing.
    pub fn fader() -> Self {
        Self {
            fader: true,
            ..Self::knob()
        }
    }

    /// Take a fader's track from `control`. Call it from
    /// [`Binding::attach`]; a knob needs nothing from its control.
    pub fn attach(&mut self, control: &ControlSpec) {
        if self.fader {
            self.track = Some(FaderGeometry::new(control.rect));
        }
    }

    /// Whether a drag is under way, from [`Move::Begin`] to [`Move::End`].
    /// A binding whose meaning depends on other params (a mode switch)
    /// reads them only while this is false, so a drag keeps the meaning it
    /// began with.
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Handle `event` on the control, which stands at `position` (0..1
    /// along the travel; it need not be a param's normalized value), and
    /// say what the binding should do, if anything.
    pub fn on_event(&mut self, event: &ControlEvent, position: f32) -> Option<Move> {
        match event {
            ControlEvent::Press {
                pos,
                button: MouseButton::Left,
                ..
            } => {
                self.jump = self
                    .track
                    .and_then(|g| (!g.cap(position).contains(*pos)).then(|| g.value_at(pos.y)));
                None
            }
            ControlEvent::DragStart { .. } => {
                self.jump = None;
                self.drag = Some(position);
                Some(Move::Begin)
            }
            ControlEvent::Drag { delta, mods, .. } => {
                let from = self.drag?;
                let px = if self.fader {
                    self.track?.travel()
                } else {
                    self.drag_px
                };
                let gain = if mods.shift { self.fine } else { 1.0 };
                let next = (from - delta.y / px * gain).clamp(0.0, 1.0);
                self.drag = Some(next);
                Some(Move::Set(next))
            }
            ControlEvent::DragEnd { .. } => self.drag.take().map(|_| Move::End),
            ControlEvent::Click { count, mods } if *count >= 2 || mods.cmd => {
                self.jump = None;
                Some(Move::Reset)
            }
            ControlEvent::Click { .. } => self.jump.take().map(Move::Commit),
            ControlEvent::Wheel { delta, mods } if delta.y != 0.0 => {
                let step = if self.steps > 1 {
                    delta.y.signum() / f32::from(self.steps - 1)
                } else {
                    let gain = if mods.shift { self.fine } else { 1.0 };
                    delta.y * self.wheel_step * gain
                };
                Some(Move::Commit((position + step).clamp(0.0, 1.0)))
            }
            _ => None,
        }
    }

    /// Answer a [`Move::Set`] that the binding stopped short of, at a limit
    /// of its own, with the position it took: the drag goes on from there,
    /// so turning back responds at once. A binding that only rounds or
    /// snaps the position doesn't answer, so the drag goes on from the
    /// position asked and a slow drag still reaches the next step. Outside
    /// a drag this does nothing.
    pub fn hold(&mut self, position: f32) {
        if let Some(drag) = &mut self.drag {
            *drag = position.clamp(0.0, 1.0);
        }
    }
}

/// Drive one param from `travel`, the position being its normalized value:
/// what [`ParamKnob`] and [`ParamFader`] do.
fn drive(travel: &mut Travel, p: ParamIndex, event: &ControlEvent, edit: &mut Edit<'_>) {
    match travel.on_event(event, edit.get_normalized(p)) {
        Some(Move::Begin) => edit.begin(p),
        Some(Move::Set(position)) => edit.set_normalized(p, position),
        Some(Move::End) => edit.end(p),
        Some(Move::Commit(position)) => edit.commit_normalized(p, position),
        Some(Move::Reset) => edit.reset(p),
        None => {}
    }
}

/// The default knob behaviour, bound to one param:
///
/// | Input | Effect |
/// |---|---|
/// | Vertical drag | full range over [`ParamKnob::drag_px`] logical px (up increases) |
/// | Shift held | × [`ParamKnob::fine`] sensitivity, switchable mid-drag |
/// | Double-click, or Cmd-click | reset to default |
/// | Wheel | [`ParamKnob::wheel_step`] per line (× fine with shift) |
///
/// Every edit is bracketed by a gesture. On a stepped param (a wave
/// rotary) a drag moves through the positions, the wheel
/// steps one position per line, and the widget is told the position
/// count for its detents. Its handling is a [`Travel`].
#[derive(Clone, Debug)]
pub struct ParamKnob {
    param: [ParamIndex; 1],
    /// Pixels of vertical drag for the full range. Default 200.
    pub drag_px: f32,
    /// Sensitivity multiplier while Shift is held. Default 0.1.
    pub fine: f32,
    /// Normalized change per wheel line. Default 0.01.
    pub wheel_step: f32,
    /// The handling; its `steps` are a stepped param's position count
    /// (from `attach`), else 0.
    travel: Travel,
}

impl ParamKnob {
    pub fn new(param: ParamIndex) -> Self {
        Self {
            param: [param],
            drag_px: 200.0,
            fine: 0.1,
            wheel_step: 0.01,
            travel: Travel::knob(),
        }
    }

    /// Whether a drag of this knob is under way.
    pub fn dragging(&self) -> bool {
        self.travel.dragging()
    }

    pub fn param(&self) -> ParamIndex {
        self.param[0]
    }
}

impl Binding for ParamKnob {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        self.travel.drag_px = self.drag_px;
        self.travel.fine = self.fine;
        self.travel.wheel_step = self.wheel_step;
        let p = self.param();
        drive(&mut self.travel, p, event, edit);
    }

    fn display(&self, model: &Model) -> WidgetState {
        let p = self.param();
        if self.travel.steps > 0 {
            return WidgetState::stepped(model.get_normalized(p), self.travel.steps);
        }
        let origin = if model.spec(p).is_bipolar() { 0.5 } else { 0.0 };
        WidgetState::from_origin(model.get_normalized(p), origin)
    }

    fn params(&self) -> &[ParamIndex] {
        &self.param
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        let spec = spec_of(specs, self.param())?;
        control_is("ParamKnob", control, ControlKind::Knob)?;
        if let ParamKind::Stepped { labels } = spec.kind {
            self.travel.steps = u16::try_from(labels.len()).unwrap_or(u16::MAX);
            return Ok(());
        }
        continuous("ParamKnob", spec)
    }
}

/// Requires `spec` to be continuous, for bindings that drive a range.
fn continuous(binding: &str, spec: &ParamSpec) -> Result<(), String> {
    match spec.kind {
        ParamKind::Continuous => Ok(()),
        ParamKind::Stepped { .. } | ParamKind::Toggle { .. } => Err(format!(
            "uses {binding} on param \"{}\", which is discrete ({}). {binding} needs a \
             continuous param; use a selector, toggle or radio control for discrete ones",
            spec.name,
            if matches!(spec.kind, ParamKind::Toggle { .. }) {
                "a toggle"
            } else {
                "stepped"
            }
        )),
    }
}

/// Requires `control` to be of `kind`.
fn control_is(binding: &str, control: &ControlSpec, kind: ControlKind) -> Result<(), String> {
    if control.kind == kind {
        Ok(())
    } else {
        Err(format!(
            "is a {} but is bound with {binding}, which drives {}s. Use the {}'s own binding",
            control.kind.as_str(),
            kind.as_str(),
            control.kind.as_str()
        ))
    }
}

/// The default fader behaviour, bound to one continuous param (or a
/// stepped one with many positions, as a split point over 128 notes:
/// the value lands on positions and the wheel steps one):
///
/// | Input | Effect |
/// |---|---|
/// | Drag (anywhere) | moves the value with the pointer, 1:1 with the cap |
/// | Shift held | × [`ParamFader::fine`] sensitivity |
/// | Click on the track | jumps the cap to the pointer |
/// | Double-click, or Cmd-click | reset to default |
/// | Wheel | [`ParamFader::wheel_step`] per line (× fine with shift) |
///
/// Every edit is bracketed by a gesture. Its handling is a [`Travel`].
#[derive(Clone, Debug)]
pub struct ParamFader {
    param: [ParamIndex; 1],
    /// Sensitivity multiplier while Shift is held. Default 0.1.
    pub fine: f32,
    /// Normalized change per wheel line. Default 0.01.
    pub wheel_step: f32,
    /// The handling, with the track from `attach`; its `steps` are a
    /// stepped param's position count, else 0.
    travel: Travel,
}

impl ParamFader {
    pub fn new(param: ParamIndex) -> Self {
        Self {
            param: [param],
            fine: 0.1,
            wheel_step: 0.01,
            travel: Travel::fader(),
        }
    }

    pub fn param(&self) -> ParamIndex {
        self.param[0]
    }
}

impl Binding for ParamFader {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        self.travel.fine = self.fine;
        self.travel.wheel_step = self.wheel_step;
        let p = self.param();
        drive(&mut self.travel, p, event, edit);
    }

    fn display(&self, model: &Model) -> WidgetState {
        WidgetState::value(model.get_normalized(self.param()))
    }

    fn params(&self) -> &[ParamIndex] {
        &self.param
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        let spec = spec_of(specs, self.param())?;
        control_is("ParamFader", control, ControlKind::Fader)?;
        if let ParamKind::Stepped { labels } = spec.kind {
            self.travel.steps = u16::try_from(labels.len()).unwrap_or(u16::MAX);
        } else {
            continuous("ParamFader", spec)?;
        }
        self.travel.attach(control);
        Ok(())
    }
}

/// The default selector behaviour, bound to one stepped param. It also
/// drives a three-way toggle (a `toggle` whose skin has a frame per
/// position): a click above, on or below the middle picks that position.
///
/// | Input | Effect |
/// |---|---|
/// | Drag (anywhere) | moves the cap with the pointer, snapping to detents |
/// | Click | selects the position nearest the pointer |
/// | Cmd-click | reset to default |
/// | Wheel | one position per line |
///
/// Every edit is bracketed by a gesture, and only whole positions ever
/// reach the model.
#[derive(Clone, Debug)]
pub struct ParamSelector {
    param: [ParamIndex; 1],
    geometry: Option<FaderGeometry>,
    positions: u16,
    /// Unsnapped position during a drag, so small moves accumulate.
    drag: Option<f32>,
    /// The position a press would select, if it becomes a click.
    pick: Option<f32>,
}

impl ParamSelector {
    pub fn new(param: ParamIndex) -> Self {
        Self {
            param: [param],
            geometry: None,
            positions: 0,
            drag: None,
            pick: None,
        }
    }

    pub fn param(&self) -> ParamIndex {
        self.param[0]
    }

    fn set(&self, edit: &mut Edit<'_>, normalized: f32) {
        let p = self.param();
        edit.commit_normalized(p, normalized);
    }
}

impl Binding for ParamSelector {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        let p = self.param();
        match event {
            ControlEvent::Press {
                pos,
                button: MouseButton::Left,
                ..
            } => self.pick = self.geometry.map(|g| g.value_at(pos.y)),
            ControlEvent::DragStart { .. } => {
                self.pick = None;
                edit.begin(p);
                self.drag = Some(edit.get_normalized(p));
            }
            ControlEvent::Drag { delta, .. } => {
                if let (Some(pos), Some(g)) = (self.drag, self.geometry) {
                    let next = (pos - delta.y / g.travel()).clamp(0.0, 1.0);
                    self.drag = Some(next);
                    edit.set_normalized(p, next);
                }
            }
            ControlEvent::DragEnd { .. } if self.drag.is_some() => {
                self.drag = None;
                edit.end(p);
            }
            ControlEvent::Click { mods, .. } if mods.cmd => {
                self.pick = None;
                edit.reset(p);
            }
            ControlEvent::Click { .. } => {
                if let Some(value) = self.pick.take() {
                    self.set(edit, value);
                }
            }
            ControlEvent::Wheel { delta, .. } if delta.y != 0.0 && self.positions > 1 => {
                let step = delta.y.signum() / f32::from(self.positions - 1);
                self.set(edit, edit.get_normalized(p) + step);
            }
            _ => {}
        }
    }

    fn display(&self, model: &Model) -> WidgetState {
        WidgetState::stepped(model.get_normalized(self.param()), self.positions)
    }

    fn params(&self) -> &[ParamIndex] {
        &self.param
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        let spec = spec_of(specs, self.param())?;
        if control.kind != ControlKind::Toggle {
            control_is("ParamSelector", control, ControlKind::Selector)?;
        }
        let ParamKind::Stepped { labels } = spec.kind else {
            return Err(format!(
                "uses ParamSelector on param \"{}\", which is not stepped. Make it \
                 ParamSpec::stepped(..), or use a fader for a continuous param",
                spec.name
            ));
        };
        if let (ControlKind::Toggle, Some(skin)) = (control.kind, control.skin)
            && skin.frames().len() != labels.len()
        {
            return Err(format!(
                "is a toggle with skin \"{}\" of {} frames, but param \"{}\" has {} positions. \
                 Give the skin one frame per position, foot first (down, middle, up)",
                skin.name(),
                skin.frames().len(),
                spec.name,
                labels.len()
            ));
        }
        self.positions = labels.len() as u16;
        self.geometry = Some(FaderGeometry::new(control.rect));
        Ok(())
    }
}

/// A drop-down over a stepped param: a click asks the view for a menu of
/// the param's choices (`UiRequest::Menu`), and the view commits the one
/// chosen as a gesture. The wheel steps through the choices.
#[derive(Debug)]
pub struct ParamDropDown {
    param: [ParamIndex; 1],
    control: Option<silkscreen_core::ControlId>,
    positions: u16,
}

impl ParamDropDown {
    pub fn new(param: ParamIndex) -> Self {
        Self {
            param: [param],
            control: None,
            positions: 0,
        }
    }

    pub fn param(&self) -> ParamIndex {
        self.param[0]
    }
}

impl Binding for ParamDropDown {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        let p = self.param();
        match event {
            ControlEvent::Click { mods, .. } if mods.cmd => edit.reset(p),
            ControlEvent::Click { .. } => {
                if let Some(control) = self.control {
                    edit.request(crate::model::UiRequest::Menu { control, param: p });
                }
            }
            // Scrolling up moves to the previous choice, as in the menu.
            ControlEvent::Wheel { delta, .. } if delta.y != 0.0 && self.positions > 1 => {
                let next =
                    (edit.get(p) - delta.y.signum()).clamp(0.0, f32::from(self.positions - 1));
                edit.commit(p, next);
            }
            _ => {}
        }
    }

    fn display(&self, model: &Model) -> WidgetState {
        WidgetState::stepped(model.get_normalized(self.param()), self.positions)
    }

    fn params(&self) -> &[ParamIndex] {
        &self.param
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        let spec = spec_of(specs, self.param())?;
        control_is("ParamDropDown", control, ControlKind::DropDown)?;
        let ParamKind::Stepped { labels } = spec.kind else {
            return Err(format!(
                "uses ParamDropDown on param \"{}\", which is not stepped. Make it \
                 ParamSpec::stepped(..) with a label per choice",
                spec.name
            ));
        };
        self.positions = labels.len() as u16;
        self.control = Some(control.id);
        Ok(())
    }
}

/// The preset field: a click on its name asks the view for the preset
/// browser (`UiRequest::Presets`); a click on the ‹ or › at its ends
/// steps to the previous or next preset (`UiRequest::PresetStep`,
/// design/presets.md). Bound to no param; the field shows the current preset's
/// name, which the editor keeps.
#[derive(Debug, Default)]
pub struct PresetButton {
    control: Option<silkscreen_core::ControlId>,
    rect: silkscreen_core::Rect,
    /// Where the last press landed: -1 the ‹, 1 the ›, 0 the name.
    zone: i8,
}

/// How wide a preset field's ‹ and › zones are: `w`'s quarter, at most 16.
pub fn preset_arrow_w(w: f32) -> f32 {
    (w / 4.0).min(16.0)
}

impl PresetButton {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Binding for PresetButton {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        use crate::model::UiRequest;
        match (event, self.control) {
            (ControlEvent::Press { pos, .. }, _) => {
                let arrow = preset_arrow_w(self.rect.w);
                self.zone = if pos.x < self.rect.x + arrow {
                    -1
                } else {
                    i8::from(pos.x >= self.rect.right() - arrow)
                };
            }
            (ControlEvent::Click { .. }, Some(control)) => edit.request(match self.zone {
                0 => UiRequest::Presets { control },
                z => UiRequest::PresetStep { forward: z > 0 },
            }),
            _ => {}
        }
    }

    fn display(&self, _: &Model) -> WidgetState {
        WidgetState::default()
    }

    fn params(&self) -> &[ParamIndex] {
        &[]
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        _specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        control_is("PresetButton", control, ControlKind::Preset)?;
        self.control = Some(control.id);
        self.rect = control.rect;
        Ok(())
    }
}

/// What a preset bar's [`PresetCommand`] button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresetAction {
    Save,
    SaveAs,
    Init,
    Randomise,
    Previous,
    Next,
    Browse,
}

/// A preset bar button (design/presets.md): an `action.<name>` control whose
/// click saves, saves as, inits, steps, or opens the browser.
#[derive(Debug)]
pub struct PresetCommand {
    action: PresetAction,
    control: Option<silkscreen_core::ControlId>,
}

impl PresetCommand {
    pub fn new(action: PresetAction) -> Self {
        Self {
            action,
            control: None,
        }
    }
    pub fn save() -> Self {
        Self::new(PresetAction::Save)
    }
    pub fn save_as() -> Self {
        Self::new(PresetAction::SaveAs)
    }
    pub fn init() -> Self {
        Self::new(PresetAction::Init)
    }
    pub fn randomise() -> Self {
        Self::new(PresetAction::Randomise)
    }
}

impl Binding for PresetCommand {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        use crate::model::UiRequest;
        let (ControlEvent::Click { .. }, Some(control)) = (event, self.control) else {
            return;
        };
        edit.request(match self.action {
            PresetAction::Save => UiRequest::PresetSave,
            PresetAction::SaveAs => UiRequest::PresetSaveAs,
            PresetAction::Init => UiRequest::PresetInit,
            PresetAction::Randomise => UiRequest::PresetRandomise,
            PresetAction::Previous => UiRequest::PresetStep { forward: false },
            PresetAction::Next => UiRequest::PresetStep { forward: true },
            PresetAction::Browse => UiRequest::Presets { control },
        });
    }

    fn display(&self, _: &Model) -> WidgetState {
        WidgetState::default()
    }

    fn params(&self) -> &[ParamIndex] {
        &[]
    }

    fn describe(&self, _: &Model) -> Option<String> {
        Some(
            match self.action {
                PresetAction::Save => "Save preset",
                PresetAction::SaveAs => "Save preset as…",
                PresetAction::Init => "Init: every control to its default",
                PresetAction::Randomise => "Random: a new sound from scratch",
                PresetAction::Previous => "Previous preset",
                PresetAction::Next => "Next preset",
                PresetAction::Browse => "Browse presets",
            }
            .to_owned(),
        )
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        _specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        control_is("PresetCommand", control, ControlKind::Action)?;
        self.control = Some(control.id);
        Ok(())
    }
}

/// A level key: an `action.<name>` control whose click
/// sets `param`, a linear gain, so the slow peak the engine reports as
/// meter `meter` (measured before that gain) lands at `target_db` dBFS
/// (`UiRequest::MatchLevel`). One press, one undo step; nothing keeps
/// acting after it.
#[derive(Debug)]
pub struct LevelCommand {
    meter: usize,
    param: [ParamIndex; 1],
    target_db: f32,
    name: Option<&'static str>,
    control: Option<silkscreen_core::ControlId>,
}

impl LevelCommand {
    pub fn new(meter: usize, param: ParamIndex, target_db: f32) -> Self {
        Self {
            meter,
            param: [param],
            target_db,
            name: None,
            control: None,
        }
    }
}

impl Binding for LevelCommand {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        if let (ControlEvent::Click { .. }, Some(_)) = (event, self.control) {
            edit.request(crate::model::UiRequest::MatchLevel {
                meter: self.meter,
                param: self.param[0],
                target_db: self.target_db,
            });
        }
    }

    fn display(&self, _: &Model) -> WidgetState {
        WidgetState::default()
    }

    /// None: the key sets its param by request, not by gesture.
    fn params(&self) -> &[ParamIndex] {
        &[]
    }

    fn describe(&self, _: &Model) -> Option<String> {
        Some(format!(
            "{} so the loudest of the last few seconds peaks at {} dB",
            self.name.unwrap_or("Level"),
            fmt_db(self.target_db)
        ))
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        control_is("LevelCommand", control, ControlKind::Action)?;
        let spec = specs.get(self.param[0].index()).ok_or_else(|| {
            format!(
                "sets param {}, which isn't in the table. Give LevelCommand a param of this plugin's",
                self.param[0].index()
            )
        })?;
        if spec.kind.is_discrete() || spec.min < 0.0 {
            return Err(format!(
                "sets {}, which isn't a linear gain (continuous, from 0 up). Give LevelCommand a gain param",
                spec.name
            ));
        }
        self.name = Some(spec.name);
        self.control = Some(control.id);
        Ok(())
    }
}

/// A note-learn button (design/model.md, Note learn): a `button.<name>`
/// whose click arms a learn of `param`, a note number, from engine value
/// slot `source`; a second click, before a note comes, cancels. Its lamp
/// is lit while it waits. The note, when it comes, sets `param` to its key
/// as one undo step.
#[derive(Debug)]
pub struct LearnButton {
    learning: crate::model::Learning,
    params: [ParamIndex; 1],
    name: Option<&'static str>,
}

impl LearnButton {
    pub fn new(param: ParamIndex, source: usize) -> Self {
        Self {
            learning: crate::model::Learning { param, source },
            params: [param],
            name: None,
        }
    }

    fn waiting(&self, model: &Model) -> bool {
        model.learning() == Some(self.learning)
    }
}

impl Binding for LearnButton {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        if let ControlEvent::Click { .. } = event {
            let next = (!self.waiting(edit.model())).then_some(self.learning);
            edit.set_learning(next);
        }
    }

    fn display(&self, model: &Model) -> WidgetState {
        WidgetState::stepped(if self.waiting(model) { 1.0 } else { 0.0 }, 2)
    }

    /// The learnt param: a note learnt repaints the lamp.
    fn params(&self) -> &[ParamIndex] {
        &self.params
    }

    fn describe(&self, model: &Model) -> Option<String> {
        let name = self.name.unwrap_or("Note");
        Some(if self.waiting(model) {
            format!("Play a note for {name}; click to cancel")
        } else {
            let note = model.get(self.params[0]);
            format!("Learn {name} ({note:.0}) from the next note played")
        })
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        control_is("LearnButton", control, ControlKind::Button)?;
        let spec = specs.get(self.params[0].index()).ok_or_else(|| {
            format!(
                "learns param {}, which isn't in the table. Give LearnButton a param of this plugin's",
                self.params[0].index()
            )
        })?;
        let slots = silkscreen_bridge::telemetry::ENGINE_VALUES;
        if self.learning.source >= slots {
            return Err(format!(
                "learns {} from engine value {}, but an engine reports {slots}. \
                 Give LearnButton a slot under {slots}",
                spec.name, self.learning.source
            ));
        }
        self.name = Some(spec.name);
        Ok(())
    }
}

/// `db` as a key's tooltip says it: "−3", "+6".
fn fmt_db(db: f32) -> String {
    if db < 0.0 {
        format!("\u{2212}{}", -db)
    } else if db > 0.0 {
        format!("+{db}")
    } else {
        "0".to_owned()
    }
}

/// A tab of a page group ([design/faceplates.md]): a click shows its page. Its
/// lamp, if given a toggle param, is lit while that param is on, so it
/// follows automation on a hidden page.
///
/// [design/faceplates.md]: https://github.com/Vulpus-Labs/silkscreen/blob/main/design/faceplates.md
#[derive(Clone, Debug, Default)]
pub struct TabButton {
    control: Option<silkscreen_core::ControlId>,
    lamp: Option<[ParamIndex; 1]>,
}

impl TabButton {
    pub fn new() -> Self {
        Self::default()
    }

    /// Light the tab's lamp while toggle `param` is on.
    #[must_use]
    pub fn lamp(mut self, param: ParamIndex) -> Self {
        self.lamp = Some([param]);
        self
    }
}

impl Binding for TabButton {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        if let (ControlEvent::Press { .. }, Some(control)) = (event, self.control) {
            edit.request(crate::model::UiRequest::ShowPage { control });
        }
    }

    fn display(&self, model: &Model) -> WidgetState {
        let on = self.lamp.is_some_and(|[p]| model.get(p) >= 0.5);
        WidgetState::value(if on { 1.0 } else { 0.0 })
    }

    fn params(&self) -> &[ParamIndex] {
        self.lamp.as_ref().map_or(&[], |p| &p[..])
    }

    fn describe(&self, _: &Model) -> Option<String> {
        None
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        _specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        if !matches!(control.kind, ControlKind::Tab { .. }) {
            return Err(format!(
                "is a {} but is bound with TabButton, which drives tabs. Use the {}'s own binding",
                control.kind.as_str(),
                control.kind.as_str()
            ));
        }
        self.control = Some(control.id);
        Ok(())
    }
}

/// A display-only control's binding (`scope`, `meter`, or a `canvas`
/// that only shows): no params, no input, nothing to describe. The
/// editor feeds its widget directly ([design/engine-bridge.md]).
///
/// [design/engine-bridge.md]: https://github.com/Vulpus-Labs/silkscreen/blob/main/design/engine-bridge.md
#[derive(Clone, Copy, Debug, Default)]
pub struct Unbound;

impl Binding for Unbound {
    fn on_event(&mut self, _: &ControlEvent, _: &mut Edit<'_>) {}

    fn display(&self, _: &Model) -> WidgetState {
        WidgetState::default()
    }

    fn params(&self) -> &[ParamIndex] {
        &[]
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        _specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        if control.kind.is_display() || control.kind == ControlKind::Canvas {
            Ok(())
        } else {
            Err(format!(
                "is a {} but is bound with Unbound, which binds only display controls (scope, meter, canvas). Use the {}'s own binding",
                control.kind.as_str(),
                control.kind.as_str()
            ))
        }
    }
}

/// The default switch behaviour for toggles and latching buttons, bound
/// to one toggle param: each click flips it, as a bracketed gesture.
#[derive(Clone, Debug)]
pub struct ParamToggle {
    param: [ParamIndex; 1],
}

impl ParamToggle {
    pub fn new(param: ParamIndex) -> Self {
        Self { param: [param] }
    }

    pub fn param(&self) -> ParamIndex {
        self.param[0]
    }
}

impl Binding for ParamToggle {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        if let ControlEvent::Click { .. } = event {
            let p = self.param();
            let flipped = 1.0 - edit.get_normalized(p).round();
            edit.commit_normalized(p, flipped);
        }
    }

    fn display(&self, model: &Model) -> WidgetState {
        WidgetState::stepped(model.get_normalized(self.param()), 2)
    }

    fn params(&self) -> &[ParamIndex] {
        &self.param
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        let spec = spec_of(specs, self.param())?;
        if !matches!(control.kind, ControlKind::Toggle | ControlKind::Button) {
            return Err(format!(
                "is a {} but is bound with ParamToggle, which drives toggles and buttons. Use the {}'s own binding",
                control.kind.as_str(),
                control.kind.as_str()
            ));
        }
        if let Some(skin) = control.skin
            && skin.frames().len() != 2
        {
            return Err(format!(
                "has skin \"{}\" of {} frames, a {}-way switch, but is bound with ParamToggle, \
                 which flips between two. Bind it with ParamSelector to a stepped param",
                skin.name(),
                skin.frames().len(),
                skin.frames().len()
            ));
        }
        if !matches!(spec.kind, ParamKind::Toggle { .. }) {
            return Err(format!(
                "uses ParamToggle on param \"{}\", which is not a toggle. Make it ParamSpec::toggle(..)",
                spec.name
            ));
        }
        Ok(())
    }
}

/// One button of a radio group: clicking it sets the group's stepped param
/// to this button's position. The position comes from the control
/// (`radio.<group>.<position>`), so every button of a group is bound the
/// same way: `ParamRadio::new(TUNING)`.
#[derive(Clone, Debug)]
pub struct ParamRadio {
    param: [ParamIndex; 1],
    position: u16,
}

impl ParamRadio {
    pub fn new(param: ParamIndex) -> Self {
        Self {
            param: [param],
            position: 0,
        }
    }

    pub fn param(&self) -> ParamIndex {
        self.param[0]
    }
}

impl Binding for ParamRadio {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        let p = self.param();
        let position = f32::from(self.position);
        if let ControlEvent::Click { .. } = event
            && edit.get(p) != position
        {
            edit.commit(p, position);
        }
    }

    fn display(&self, model: &Model) -> WidgetState {
        let on = model.get(self.param()) == f32::from(self.position);
        WidgetState::stepped(if on { 1.0 } else { 0.0 }, 2)
    }

    fn params(&self) -> &[ParamIndex] {
        &self.param
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        layout: &Layout,
    ) -> Result<(), String> {
        let spec = spec_of(specs, self.param())?;
        let ControlKind::Radio { group, position } = control.kind else {
            return Err(format!(
                "is a {} but is bound with ParamRadio, which drives radio buttons \
                 (radio.<group>.<position>). Use the {}'s own binding",
                control.kind.as_str(),
                control.kind.as_str()
            ));
        };
        let buttons = layout.radio_group(group).len();
        let ParamKind::Stepped { labels } = spec.kind else {
            return Err(format!(
                "uses ParamRadio on param \"{}\", which is not stepped. Make it \
                 ParamSpec::stepped(..) with one label per button of group \"{group}\"",
                spec.name
            ));
        };
        if labels.len() != buttons {
            return Err(format!(
                "is in radio group \"{group}\", which has {buttons} buttons, but param \"{}\" has {} \
                 positions. Give the param one label per button",
                spec.name,
                labels.len()
            ));
        }
        self.position = position;
        Ok(())
    }
}

/// A key that picks one position of a stepped param: a click sets the param
/// to `position`, and the key is lit while the param is there. A row of
/// such keys, one per position, is a radio group drawn as buttons.
///
/// Clicking a key that is already lit changes nothing and makes no gesture
/// (as [`ParamRadio`] does), unless [`return_to`](Self::return_to) names a
/// position to fall back to: then it sets that, for a solo-like key that
/// clicks off again. `attach` checks that the control is a button or a
/// toggle, that the param is stepped, and that both positions exist.
#[derive(Clone, Debug)]
pub struct ParamPick {
    param: [ParamIndex; 1],
    position: u16,
    off: Option<u16>,
}

impl ParamPick {
    /// A key that sets `param` to `position`.
    pub fn new(param: ParamIndex, position: u16) -> Self {
        Self {
            param: [param],
            position,
            off: None,
        }
    }

    /// Pressed while lit, set the param to `position` instead of leaving
    /// it, so the key clicks on and off.
    #[must_use]
    pub fn return_to(mut self, position: u16) -> Self {
        self.off = Some(position);
        self
    }

    pub fn param(&self) -> ParamIndex {
        self.param[0]
    }
}

impl Binding for ParamPick {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        if let ControlEvent::Click { .. } = event {
            let p = self.param();
            let here = edit.get(p) == f32::from(self.position);
            match (here, self.off) {
                (false, _) => edit.commit(p, f32::from(self.position)),
                (true, Some(off)) => edit.commit(p, f32::from(off)),
                (true, None) => {}
            }
        }
    }

    fn display(&self, model: &Model) -> WidgetState {
        let on = model.get(self.param()) == f32::from(self.position);
        WidgetState::stepped(if on { 1.0 } else { 0.0 }, 2)
    }

    fn params(&self) -> &[ParamIndex] {
        &self.param
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        let spec = spec_of(specs, self.param())?;
        if !matches!(control.kind, ControlKind::Toggle | ControlKind::Button) {
            return Err(format!(
                "is a {} but is bound with ParamPick, which drives buttons and toggles. \
                 Use the {}'s own binding",
                control.kind.as_str(),
                control.kind.as_str()
            ));
        }
        let ParamKind::Stepped { labels } = spec.kind else {
            return Err(format!(
                "uses ParamPick on param \"{}\", which is not stepped. Make it \
                 ParamSpec::stepped(..) with a label for each position the keys pick; \
                 for an on/off param use ParamToggle",
                spec.name
            ));
        };
        let check = |what: &str, position: u16| {
            if usize::from(position) < labels.len() {
                return Ok(());
            }
            let list = if labels.len() <= 8 {
                let quoted: Vec<String> = labels.iter().map(|l| format!("\"{l}\"")).collect();
                format!(" ({})", quoted.join(", "))
            } else {
                String::new()
            };
            Err(format!(
                "picks {what} {position} of param \"{}\", which has {} positions{list}, \
                 numbered from 0. Pick a position below {}",
                spec.name,
                labels.len(),
                labels.len()
            ))
        };
        check("position", self.position)?;
        if let Some(off) = self.off {
            check("return position", off)?;
        }
        Ok(())
    }
}

/// A key that sends the engine a momentary command on press
/// (`UiRequest::Action`, `Engine::action(id, value)`): an audition key, say.
/// Nothing is set, saved, automated or undone. It acts on a press of any
/// mouse button, not a click, so it is quick; with
/// [`shift_value`](Self::shift_value) a press with Shift held sends another
/// value, for an accented hit.
///
/// The tooltip is the text given to [`tooltip`](Self::tooltip), so it can
/// name what this key plays; without one the control has none.
#[derive(Clone, Debug)]
pub struct ActionButton {
    id: u16,
    value: f32,
    shift_value: Option<f32>,
    tooltip: Option<String>,
}

impl ActionButton {
    /// A key that sends action `id` with `value`.
    pub fn new(id: u16, value: f32) -> Self {
        Self {
            id,
            value,
            shift_value: None,
            tooltip: None,
        }
    }

    /// Send `value` instead when Shift is held.
    #[must_use]
    pub fn shift_value(mut self, value: f32) -> Self {
        self.shift_value = Some(value);
        self
    }

    /// The tooltip, e.g. "Play KICK; Shift-click accented".
    #[must_use]
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(text.into());
        self
    }
}

impl Binding for ActionButton {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        if let ControlEvent::Press { mods, .. } = event {
            let value = match self.shift_value {
                Some(shifted) if mods.shift => shifted,
                _ => self.value,
            };
            edit.request(crate::model::UiRequest::Action { id: self.id, value });
        }
    }

    fn display(&self, _: &Model) -> WidgetState {
        WidgetState::default()
    }

    /// None: the key sends a request, not a param change.
    fn params(&self) -> &[ParamIndex] {
        &[]
    }

    fn describe(&self, _: &Model) -> Option<String> {
        self.tooltip.clone()
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        _specs: &[ParamSpec],
        _layout: &Layout,
    ) -> Result<(), String> {
        if matches!(control.kind, ControlKind::Action | ControlKind::Button) {
            Ok(())
        } else {
            Err(format!(
                "is a {} but is bound with ActionButton, which drives keys (action.<name>, \
                 button.<name>). Use the {}'s own binding",
                control.kind.as_str(),
                control.kind.as_str()
            ))
        }
    }
}

/// A binding built from closures, for custom behaviour.
pub struct FnBinding<E, D> {
    params: Vec<ParamIndex>,
    on_event: E,
    display: D,
}

impl<E, D> std::fmt::Debug for FnBinding<E, D> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FnBinding")
            .field("params", &self.params)
            .finish_non_exhaustive()
    }
}

/// Build a binding from closures. `params` lists the params `display`
/// reads.
pub fn from_fn<E, D>(params: &[ParamIndex], on_event: E, display: D) -> FnBinding<E, D>
where
    E: FnMut(&ControlEvent, &mut Edit<'_>),
    D: Fn(&Model) -> WidgetState,
{
    FnBinding {
        params: params.to_vec(),
        on_event,
        display,
    }
}

impl<E, D> Binding for FnBinding<E, D>
where
    E: FnMut(&ControlEvent, &mut Edit<'_>),
    D: Fn(&Model) -> WidgetState,
{
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        (self.on_event)(event, edit);
    }

    fn display(&self, model: &Model) -> WidgetState {
        (self.display)(model)
    }

    fn params(&self) -> &[ParamIndex] {
        &self.params
    }
}
