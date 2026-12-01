use cosmic::iced::{Color, Rectangle, Size};
use cosmic::widget;
use cosmic::widget::canvas;
use azura_comp::hooks::{Decorations, Hooks};
use azura_comp::shell::element::stack::{
    DefaultDecorations as DefaultStackDecorations, TAB_HEIGHT,
};
use azura_comp::shell::element::window::{
    DefaultDecorations as DefaultWindowDecorations, SSD_HEIGHT,
};
use std::sync::Arc;

/// The struct implementing Decorations hook
#[derive(Debug)]
struct AddIndicator<Lower> {
    lower: Lower,
    height: i32,
    // close_icon: widget::image::Handle,
}

/// An iced program drawing a circle, which we'll add to the window decorations
struct Circle {
    radius: f32,
    color: Color,
}

impl<Message, Theme, Renderer: iced_graphics::geometry::Renderer>
    canvas::Program<Message, Theme, Renderer> for Circle
{
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: cosmic::iced::mouse::Cursor,
    ) -> Vec<Renderer::Geometry> {
        let bounds = bounds.size();
        let min = bounds.height.min(bounds.width);
        let mut frame = canvas::Frame::new(renderer, Size::new(min, min));
        let circle = canvas::Path::circle(frame.center(), self.radius);
        frame.fill(&circle, self.color);
        vec![frame.into_geometry()]
    }
}

impl<Internal, Message: std::clone::Clone + 'static, Lower: Decorations<Internal, Message>>
    Decorations<Internal, Message> for AddIndicator<Lower>
{
    fn view(&self, window: &Internal) -> cosmic::Element<'_, Message> {
        let orig = self.lower.view(window);

        let icon = widget::container(canvas(Circle {
            radius: (self.height as f32 / 2.) * 0.8,
            color: Color::from_rgba(1.0, 0.2, 0.0, 1.0),
        }))
        .width(self.height as f32)
        .into();

        let window_title = widget::container( "peak window title for azura~" )
            .center_y(SSD_HEIGHT)
            // .style(widget::container::text_color(Color::WHITE))
            .into();

        // let close_icon = widget::image( include_bytes!("../resources/assets/close.png") )
        let close_icon = widget::image( "../resources/assets/close.png" )
            .width(32.0)
            .height(32.0)
            .into();

        // let controls = widget::row([
        //     close_icon
        // ])

        widget::row([
            icon,
            window_title,
            // controls
            close_icon
            // orig,
        ])
        .into()
    }
}

/// The customized cosmic-comp entrypoint
fn main() -> Result<(), Box<dyn std::error::Error>> {
    azura_comp::run(Hooks {
        window_decorations: Some(Arc::new(AddIndicator {
            height: SSD_HEIGHT,
            lower: DefaultWindowDecorations,
        })),
        stack_decorations: Some(Arc::new(AddIndicator {
            height: TAB_HEIGHT,
            lower: DefaultStackDecorations,
        })),
    })
}
