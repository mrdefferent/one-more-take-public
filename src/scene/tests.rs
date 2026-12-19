use super::*;

#[test]
fn shared_wall_coordinates_do_not_depend_on_panel_size() {
    let mut b = Builder::default();
    b.mat(Mat::Wood).box3(0., 1., 0., 2., 2., 1., 0xffffff);
    b.mat(Mat::Wood).box3(1.25, 1.5, 0., 0.5, 1., 1., 0xffffff);
    let meshes = b.finish(1.);
    let mut hits = 0;
    for face in meshes[0].vertices.as_chunks::<4>().0 {
        if !face.iter().all(|v| v.position.z == 0.5) {
            continue;
        }
        for v in face {
            if v.position == vec3(1., 2., 0.5) {
                assert!((v.uv - vec2(1., 2.) / 1.12).length() < 1e-5);
                hits += 1;
            }
        }
    }
    assert_eq!(hits, 2);
}

#[test]
fn material_batches_split_without_index_overflow() {
    let mut b = Builder::default();
    for _ in 0..420 {
        b.mat(Mat::Brick).box3(0., 0., 0., 1., 1., 1., 0xffffff);
        b.mat(Mat::Metal).cyl(0., 0., 0., 0.031, 1., 0xffffff);
    }
    b.box3(0., 0., 0., 1., 1., 1., 0xffffff);
    let meshes = b.finish(1.);
    for id in [Mat::Brick as u8, Mat::Metal as u8, 255] {
        let batches = meshes
            .iter()
            .filter(|m| m.vertices[0].color[3] == id)
            .count();
        assert!(batches >= if id == 255 { 1 } else { 2 });
    }
    for m in meshes {
        assert!(m.vertices.len() <= MAX_VERTS && m.indices.len() <= 20000);
        assert!(m
            .vertices
            .iter()
            .all(|v| v.color[3] == m.vertices[0].color[3]));
        assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
    }
}
