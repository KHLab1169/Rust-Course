#[derive(Debug)]
struct Rect {
    width: u32,
    height: u32,
}

fn area(r: &Rect) -> u32 {
    r.width * r.height
}

fn fits_inside(inner: &Rect, outer: &Rect) -> bool {
    let as_is = inner.width <= outer.width && inner.height <= outer.height;
    let turned = inner.height <= outer.width && inner.width <= outer.height;
    as_is || turned
}