use egui_demo_lib::DemoWindows;
use ggegui::Gui;
use ggez::conf::WindowMode;
use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color, DrawParam};
use ggez::{glam, input::keyboard::KeyInput, Context, ContextBuilder, GameResult};

fn main() -> GameResult {
	let (mut ctx, event_loop) = ContextBuilder::new("game_id", "author")
		.window_mode(WindowMode {
			maximized: true,
			resizable: true,
			..Default::default()
		})
		.build()?;
	ctx.gfx.window().set_resizable(true);
	let state = State::new(&mut ctx);
	event::run(ctx, event_loop, state)
}

struct State {
	gui: Gui,
	demo: DemoWindows,
}

impl State {
	pub fn new(ctx: &mut Context) -> Self {
		Self {
			gui: Gui::new(ctx),
			demo: DemoWindows::default(),
		}
	}
}

impl EventHandler for State {
	fn update(&mut self, ctx: &mut Context) -> GameResult {
		{
			let gui_ctx = self.gui.ctx(ctx);
			self.demo.ui(&gui_ctx);
		}
		self.gui.update(ctx);
		Ok(())
	}

	fn draw(&mut self, ctx: &mut Context) -> GameResult {
		let mut canvas = graphics::Canvas::from_frame(ctx, Color::BLACK);
		canvas.draw(&self.gui, DrawParam::default().dest(glam::Vec2::ZERO));
		canvas.finish(ctx)
	}

	fn key_down_event(&mut self, _ctx: &mut Context, input: KeyInput, repeat: bool) -> GameResult {
		self.gui.key_down_event(&input, repeat);
		Ok(())
	}
}
