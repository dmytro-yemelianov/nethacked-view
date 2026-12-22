//! A frame wider than 8 to 5 shows more at the sides and nothing else changes.

use nethacked_view::{sketch, Assets, Canvas, Layout, View};

const ROOM: &str = "map\n#########\n#.......#\n#.......#\n#.......#\n#...@...#\n#########\nend\n\
                    mon 3 2 mon:gnome G 11\nstatus Dlvl:1\n";

fn draw(w: usize, h: usize, layout: Layout) -> Vec<u8> {
    let mut view = View::new(Assets::builtin());
    view.set_hud(layout);
    view.take(sketch::parse(ROOM).unwrap()).unwrap();
    let mut px = vec![0; w * h];
    view.render(&mut Canvas {
        width: w,
        height: h,
        pixels: &mut px,
    });
    px
}

#[test]
fn a_wide_frame_keeps_the_middle_as_it_was() {
    let (w, wide, h) = (640, 960, 400);
    for layout in [Layout::Bar, Layout::Overlay] {
        let (a, b) = (draw(w, h, layout), draw(wide, h, layout));
        // Between the compass and the hands: the world alone.
        let (mut same, mut all) = (0, 0);
        for y in 40..200 {
            for x in 60..420 {
                all += 1;
                same += (a[y * w + x] == b[y * wide + x + (wide - w) / 2]) as usize;
            }
        }
        // The two fields of view are rounded apart: an edge may move a pixel.
        assert!(same * 100 >= all * 98, "{layout:?}: {same} of {all}");
    }
}
