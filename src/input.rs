use std::{collections::HashSet, time::Instant};

use egui::{pos2, vec2, Key, PointerButton, Pos2, RawInput};
use ggez::input::keyboard::{KeyCode, KeyInput};
use ggez::input::mouse::MouseButton;
use ggez::winit::event::ElementState;
use ggez::winit::keyboard::{ModifiersState, PhysicalKey};
/// Contains and manages everything related to the [`egui`] input
///
/// such as the location of the mouse or the pressed keys
pub struct Input {
	dt: Instant,
	pointer_pos: Pos2,
	pub(crate) raw: RawInput,
	pub(crate) scale_factor: f32,
	pressed_physical_keys: HashSet<PhysicalKey>,
}

impl Default for Input {
	/// scale_factor: 1.0
	fn default() -> Self {
		Self {
			dt: Instant::now(),
			pointer_pos: Default::default(),
			raw: Default::default(),
			scale_factor: 1.0,
			pressed_physical_keys: HashSet::new(),
		}
	}
}

impl Input {
	pub(crate) fn take(&mut self) -> RawInput {
		self.raw.predicted_dt = self.dt.elapsed().as_secs_f32();
		self.dt = Instant::now();
		self.raw.take()
	}

	/// It updates egui of what is happening in the input (keys pressed, mouse position, etc), but it doesn't updates
	/// the information of the pressed characters, to update that information you have to
	/// use the function [`text_input_event`](Input::text_input_event) or [`key_input_event`](Input::key_input_event).
	pub fn update(&mut self, ctx: &ggez::Context) {
		/*======================= Keyboard =======================*/
		let current_keys = ctx.keyboard.pressed_physical_keys.clone();
		let modifiers = translate_modifier(ctx.keyboard.active_modifiers);
		self.raw.modifiers = modifiers;

		for key in current_keys.iter() {
			if !self.pressed_physical_keys.contains(key) {
				if let Some(key) = translate_keycode(key) {
					self.raw.events.push(egui::Event::Key {
						key,
						physical_key: None,
						pressed: true,
						repeat: false,
						modifiers,
					});
				}
			}
		}

		for key in self.pressed_physical_keys.iter() {
			if !current_keys.contains(key) {
				if let Some(key) = translate_keycode(key) {
					self.raw.events.push(egui::Event::Key {
						key,
						physical_key: None,
						pressed: false,
						repeat: false,
						modifiers,
					});
				}
			}
		}

		self.pressed_physical_keys = current_keys;

		/*======================= Mouse =======================*/
		let ggez::mint::Point2 { x, y } = ctx.mouse.position();
		self.pointer_pos = pos2(x / self.scale_factor, y / self.scale_factor);
		self.raw
			.events
			.push(egui::Event::PointerMoved(self.pointer_pos));

		for button in [MouseButton::Left, MouseButton::Middle, MouseButton::Right] {
			if ctx.mouse.button_just_pressed(button) {
				self.raw.events.push(egui::Event::PointerButton {
					button: match button {
						MouseButton::Left => PointerButton::Primary,
						MouseButton::Right => PointerButton::Secondary,
						MouseButton::Middle => PointerButton::Middle,
						_ => unreachable!(),
					},
					pos: self.pointer_pos,
					pressed: true,
					modifiers: translate_modifier(ctx.keyboard.active_modifiers),
				});
			} else if ctx.mouse.button_just_released(button) {
				self.raw.events.push(egui::Event::PointerButton {
					button: match button {
						MouseButton::Left => PointerButton::Primary,
						MouseButton::Right => PointerButton::Secondary,
						MouseButton::Middle => PointerButton::Middle,
						_ => unreachable!(),
					},
					pos: self.pointer_pos,
					pressed: false,
					modifiers: translate_modifier(ctx.keyboard.active_modifiers),
				});
			}
		}
	}

	/// Set the scale_factor and update the screen_rect
	pub fn set_scale_factor(&mut self, scale_factor: f32, (w, h): (f32, f32)) {
		self.scale_factor = scale_factor;
		self.resize_event(w, h);
	}

	/// Update screen_rect data with window size
	pub fn resize_event(&mut self, w: f32, h: f32) {
		self.raw.screen_rect = Some(egui::Rect::from_min_size(
			Default::default(),
			vec2(w, h) / self.scale_factor,
		));
	}

	/// lets you know the rotation of the mouse wheel
	pub fn mouse_wheel_event(&mut self, x: f32, y: f32) {
		self.raw.events.push(egui::Event::Scroll(vec2(x, y)));
	}

	/// lets know what character is pressed on the keyboard
	pub fn text_input_event(&mut self, ch: char) {
		if is_printable(ch) {
			self.raw.events.push(egui::Event::Text(ch.to_string()));
		}
	}

	/// Feed a [`KeyInput`] event. This covers repeated key presses and text committed by IME/keyboards.
	pub fn key_input_event(&mut self, input: &KeyInput, repeat: bool) {
		if repeat {
			if let Some(key) = translate_keycode(&input.event.physical_key) {
				self.raw.events.push(egui::Event::Key {
					key,
					physical_key: None,
					pressed: true,
					repeat,
					modifiers: translate_modifier(input.mods),
				});
			}
		}

		if input.event.state == ElementState::Pressed {
			if let Some(text) = input.event.text.as_ref() {
				let filtered: String = text.chars().filter(|&ch| is_printable(ch)).collect();
				if !filtered.is_empty() {
					self.raw.events.push(egui::Event::Text(filtered));
				}
			}
		}
	}
}

#[inline]
fn translate_keycode(key: &PhysicalKey) -> Option<egui::Key> {
	use KeyCode::*;

	match key {
		PhysicalKey::Code(code) => {
			let key = match code {
				Escape => Key::Escape,
				Insert => Key::Insert,
				Home => Key::Home,
				Delete => Key::Delete,
				End => Key::End,
				PageDown => Key::PageDown,
				PageUp => Key::PageUp,
				ArrowLeft => Key::ArrowLeft,
				ArrowUp => Key::ArrowUp,
				ArrowRight => Key::ArrowRight,
				ArrowDown => Key::ArrowDown,
				Backspace => Key::Backspace,
				Enter | NumpadEnter => Key::Enter,
				Tab => Key::Tab,
				Space => Key::Space,
				Cut => Key::Cut,
				Copy => Key::Copy,
				Paste => Key::Paste,

				KeyA => Key::A,
				KeyB => Key::B,
				KeyC => Key::C,
				KeyD => Key::D,
				KeyE => Key::E,
				KeyF => Key::F,
				KeyG => Key::G,
				KeyH => Key::H,
				KeyI => Key::I,
				KeyJ => Key::J,
				KeyK => Key::K,
				KeyL => Key::L,
				KeyM => Key::M,
				KeyN => Key::N,
				KeyO => Key::O,
				KeyP => Key::P,
				KeyQ => Key::Q,
				KeyR => Key::R,
				KeyS => Key::S,
				KeyT => Key::T,
				KeyU => Key::U,
				KeyV => Key::V,
				KeyW => Key::W,
				KeyX => Key::X,
				KeyY => Key::Y,
				KeyZ => Key::Z,

				Digit0 | Numpad0 => Key::Num0,
				Digit1 | Numpad1 => Key::Num1,
				Digit2 | Numpad2 => Key::Num2,
				Digit3 | Numpad3 => Key::Num3,
				Digit4 | Numpad4 => Key::Num4,
				Digit5 | Numpad5 => Key::Num5,
				Digit6 | Numpad6 => Key::Num6,
				Digit7 | Numpad7 => Key::Num7,
				Digit8 | Numpad8 => Key::Num8,
				Digit9 | Numpad9 => Key::Num9,

				Comma | NumpadComma => Key::Comma,
				Period | NumpadDecimal => Key::Period,
				Semicolon => Key::Semicolon,
				Equal | NumpadEqual => Key::Equals,
				Minus | NumpadSubtract => Key::Minus,
				NumpadAdd => Key::Plus,
				Slash | NumpadDivide => Key::Slash,
				Backslash | IntlBackslash => Key::Backslash,
				BracketLeft => Key::OpenBracket,
				BracketRight => Key::CloseBracket,
				Backquote => Key::Backtick,
				IntlRo => Key::Slash,
				IntlYen => Key::Pipe,
				ShiftLeft | ShiftRight | ControlLeft | ControlRight | AltLeft | AltRight
				| SuperLeft | SuperRight | Hyper => return None,

				F1 => Key::F1,
				F2 => Key::F2,
				F3 => Key::F3,
				F4 => Key::F4,
				F5 => Key::F5,
				F6 => Key::F6,
				F7 => Key::F7,
				F8 => Key::F8,
				F9 => Key::F9,
				F10 => Key::F10,
				F11 => Key::F11,
				F12 => Key::F12,
				F13 => Key::F13,
				F14 => Key::F14,
				F15 => Key::F15,
				F16 => Key::F16,
				F17 => Key::F17,
				F18 => Key::F18,
				F19 => Key::F19,
				F20 => Key::F20,

				_ => return None,
			};

			Some(key)
		}
		PhysicalKey::Unidentified(_) => None,
	}
}

#[inline]
fn translate_modifier(keymods: ModifiersState) -> egui::Modifiers {
	egui::Modifiers {
		alt: keymods.intersects(ModifiersState::ALT),
		ctrl: keymods.intersects(ModifiersState::CONTROL),
		shift: keymods.intersects(ModifiersState::SHIFT),

		#[cfg(not(target_os = "macos"))]
		mac_cmd: false,
		#[cfg(not(target_os = "macos"))]
		command: keymods.intersects(ModifiersState::CONTROL),

		#[cfg(target_os = "macos")]
		mac_cmd: keymods.intersects(ModifiersState::LOGO),
		#[cfg(target_os = "macos")]
		command: keymods.intersects(ModifiersState::LOGO),
	}
}

#[inline]
fn is_printable(chr: char) -> bool {
	let is_in_private_use_area = ('\u{e000}'..='\u{f8ff}').contains(&chr)
		|| ('\u{f0000}'..='\u{ffffd}').contains(&chr)
		|| ('\u{100000}'..='\u{10fffd}').contains(&chr);

	!is_in_private_use_area && !chr.is_ascii_control()
}
