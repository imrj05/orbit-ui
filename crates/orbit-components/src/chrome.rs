use gpui::{BoxShadow, Pixels, Rgba, point, px};

// coss's 10px base radius and its derived Tailwind corner sizes.
pub(crate) const RADIUS_SM: Pixels = px(6.);
pub(crate) const RADIUS_MD: Pixels = px(8.);
pub(crate) const RADIUS_LG: Pixels = px(10.);
pub(crate) const RADIUS_2XL: Pixels = px(16.);

pub(crate) fn surface_shadow(color: Rgba) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: color.into(),
        offset: point(px(0.), px(1.)),
        blur_radius: px(2.),
        spread_radius: px(0.),
        inset: false,
    }]
}
