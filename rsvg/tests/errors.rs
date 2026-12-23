//! Tests for loading errors.
//!
//! Note that all the tests in this module are `#[ignore]`.  This is because they
//! take a much longer time to run than normal tests, as they depend upon actually
//! hitting the limits in librsvg for the number of loaded elements, or the number
//! of referenced elements during rendering.
//!
//! There is a *big* difference in the run-time of these tests when compiled with
//! `--release` versus `--debug`.  So, we will only run them in release-mode tests.

#![cfg(test)]

use rsvg::{CairoRenderer, ImplementationLimit, Loader, LoadingError, RenderingError};

#[ignore]
#[test]
fn too_many_elements() {
    let name = "tests/fixtures/errors/bug515-too-many-elements.svgz";

    assert!(matches!(
        Loader::new().read_path(name),
        Err(LoadingError::LimitExceeded(
            ImplementationLimit::TooManyLoadedElements
        ))
    ));
}

fn rendering_instancing_limit(name: &str) {
    let handle = Loader::new()
        .read_path(name)
        .unwrap_or_else(|e| panic!("could not load: {}", e));

    let surface = cairo::ImageSurface::create(cairo::Format::ARgb32, 500, 500).unwrap();
    let cr = cairo::Context::new(&surface).expect("Failed to create a cairo context");

    // Note that at least 515-patttern-billion-laughs.svg requires a viewport of this size
    // or bigger; a smaller one causes the recursive patterns to get so small that they
    // are culled out, and so the document doesn't reach the instancing limit.
    match CairoRenderer::new(&handle)
        .render_document(&cr, &cairo::Rectangle::new(0.0, 0.0, 500.0, 500.0))
    {
        Ok(_) => (),
        Err(RenderingError::LimitExceeded(ImplementationLimit::TooManyReferencedElements)) => (),
        _ => panic!("unexpected error code"),
    }
}

#[ignore]
#[test]
fn instancing_limit1() {
    rendering_instancing_limit("tests/fixtures/errors/bug323-nested-use.svg");
}

#[ignore]
#[test]
fn instancing_limit2() {
    rendering_instancing_limit("tests/fixtures/errors/bug515-pattern-billion-laughs.svg");
}

fn load(svg: &str) -> Result<rsvg::SvgHandle, LoadingError> {
    let stream = gio::MemoryInputStream::from_bytes(&glib::Bytes::from(svg.as_bytes()));
    Loader::new().read_stream(&stream, None::<&gio::File>, None::<&gio::Cancellable>)
}

fn render(svg: &str) -> Result<(), RenderingError> {
    let handle = load(svg).unwrap();
    let surface = cairo::ImageSurface::create(cairo::Format::ARgb32, 10, 10).unwrap();
    let cr = cairo::Context::new(&surface).unwrap();
    CairoRenderer::new(&handle).render_document(&cr, &cairo::Rectangle::new(0.0, 0.0, 10.0, 10.0))
}

fn nested_image(content: &str) -> String {
    format!(
        "<image width='1' height='1' href='data:image/svg+xml;base64,{}'/>",
        glib::base64_encode(content.as_bytes())
    )
}

// Each document references only 110 elements, but they multiply.
#[ignore]
#[test]
fn nested_images_share_instancing_limit() {
    let mut content = String::from("<rect width='1' height='1'/>");

    for _ in 0..3 {
        let svg = format!(
            "<svg xmlns='http://www.w3.org/2000/svg' width='10' height='10'><defs><g id='a'>{content}</g>\
             <g id='b'>{}</g></defs>{}</svg>",
            "<use href='#a'/>".repeat(10),
            "<use href='#b'/>".repeat(10),
        );
        content = nested_image(&svg);
    }

    assert!(matches!(
        render(&format!(
            "<svg xmlns='http://www.w3.org/2000/svg' width='10' height='10'>{content}</svg>"
        )),
        Err(RenderingError::LimitExceeded(
            ImplementationLimit::TooManyReferencedElements
        ))
    ));
}
