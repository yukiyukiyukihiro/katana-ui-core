use super::{CompositionLayout, Heights};

#[test]
fn diagnostics_parent_preserves_body_and_neighbors_during_resize() {
    for desired in [0., 194., 222., 250.] {
        for remaining in [
            1.,
            32.,
            58.,
            86.,
            114.,
            desired,
            desired + 1.,
            desired + 2.,
            720.,
        ] {
            let remaining = f32::max(remaining, 1.);
            let heights = Heights {
                tab_strip: 24.,
                source: 36.,
                toolbar: 40.,
                search: 28.,
                status: 28.,
                diagnostics: desired,
            };
            let rect =
                egui::Rect::from_min_size(egui::pos2(10., 20.), egui::vec2(900., remaining + 156.));
            let layout = CompositionLayout::rows(rect, heights, true);
            assert_eq!(layout.body_rect.top(), 120.);
            assert!(layout.body_rect.height() >= 1.);
            assert_eq!(layout.body_rect.bottom(), layout.search_rect.top());
            assert_eq!(layout.search_rect.bottom(), layout.diagnostics_rect.top());
            assert_eq!(layout.diagnostics_rect.bottom(), layout.status_rect.top());
            assert_eq!(layout.status_rect.bottom(), rect.bottom());
            assert_eq!(
                layout.diagnostics_rect.height(),
                desired.min((remaining - 1.).max(0.))
            );
        }
    }
}
