use prismae::Prisma;
use prismae::Scene;
use prismae::WindowBuilder;
use prismae::error::PrismaError;
use prismae::event::WindowCloseRequest;
use prismae::resources::Font;
use prismae::util::BoxSizing;
use prismae::util::Color;
use prismae::util::Size;
use prismae::util::TextAlign;

fn main() -> Result<(), PrismaError> {
    let mut prisma: Prisma = Prisma::init()?;

    let font_roboto = prisma.register::<Font>("examples/assets/font/Roboto.ttf")?;

    let mut scene = Scene::new();
    scene.document.color = Color::DARK_BLUE;
    scene.document.size = Size {
        width: 512,
        height: 1024,
    };
    let child = scene
        .create_node()
        .style(move |style| {
            style
                .text(move |text| {
                    text.content("".into())
                        .font_family(font_roboto)
                        .align(TextAlign::Center);
                })
                .background(|background| {
                    background.color(Color::TRANSPARENT);
                });
        })
        .hover(|style| {
            style.background(|background| {
                background.color(Color::DARK_RED);
            });
        })
        .id();

    scene
        .create_node()
        .style(move |style| {
            style
                .background(|background| {
                    background.color(Color::ORANGE);
                })
                .text(move |text| {
                    text.content("hola".into())
                        .font_family(font_roboto)
                        .font_size(48)
                        .align(TextAlign::Center);
                })
                .padding(|padding| {
                    padding.left(10).right(10).top(10);
                })
                .box_sizing(BoxSizing::BorderBox);
        })
        .add_child(child)?;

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
