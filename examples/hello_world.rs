use prismae::Prisma;
use prismae::Scene;
use prismae::WindowBuilder;
use prismae::error::PrismaError;
use prismae::event::WindowCloseRequest;
use prismae::resources::Font;
use prismae::util::BoxSizing;
use prismae::util::Color;
use prismae::util::Size;
use prismae::util::StyleDisplay;

fn main() -> Result<(), PrismaError> {
    let mut prisma = Prisma::init()?;

    let roboto_font = prisma.register::<Font>("examples/assets/font/Roboto.ttf")?;

    let mut scene = Scene::new();

    scene
        .create_node()
        .style(move |style| {
            style
                .size(Some(Size {
                    width: 200,
                    height: 100,
                }))
                .background(|bg| {
                    bg.color(Color::LIME);
                })
                .padding(|padding| {
                    padding.bottom(10).top(10).left(10).right(10);
                })
                .text(move |txt| {
                    txt.content("hola".into())
                        .font_family(roboto_font)
                        .font_size(48);
                })
                .display(StyleDisplay::InlineBlock)
                .box_sizing(BoxSizing::BorderBox);
        })
        .hover(|style| {
            style
                .background(|bg| {
                    bg.color(Color::GREEN);
                })
                .transform(|transform| {
                    transform.scale_x(1.5).scale_y(1.5);
                });
        });

    scene.on_event::<WindowCloseRequest>(|context, _| {
        context.close(0);
    });

    prisma.add_window(
        WindowBuilder::new("Hello World!")
            .position_centered()
            .resizable()
            .size(800, 400),
        scene,
    )?;

    prisma.run()?;
    Ok(())
}
