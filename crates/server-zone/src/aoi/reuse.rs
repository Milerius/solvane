use super::{
    Allies, AoiScratch, CharId, Grid, GridStorage, Peer, REMOTE, Visibility,
    tests::{PLAZA, peer},
};

#[test]
fn warm_view_reuses_heap_cells_visibility_rows_and_all_name_buffers() {
    let mut peers: Vec<_> = (1..=200).map(|id| peer(id, 0, 0)).collect();
    let mut grid = Grid::rebuild(GridStorage::default(), peers.len());
    for p in &peers {
        grid.insert(p, PLAZA, Allies::default());
    }
    let mut scratch = AoiScratch::default();
    let mut history = Visibility::default();
    let mut rows = Vec::new();
    grid.view_into(CharId(1), &mut history, &mut scratch, &mut rows);
    let known = history.peers.as_ptr();
    let heap = scratch.nearest.as_slice().as_ptr();
    let cells = scratch.cells.as_ptr();
    let buffer = rows.as_ptr();
    let names = rows.iter().map(|p| p.name.as_ptr()).collect::<Vec<_>>();
    let hot_x = grid.storage.hot.x_mm.as_ptr();
    let mut storage = grid.recycle();
    for tick in 1..=4 {
        let mut grid = Grid::rebuild(storage, peers.len());
        for p in &mut peers {
            p.name.replace_range(0..1, "Q");
            p.equipment[0] = tick;
            p.pos.z_mm += 2;
        }
        for p in peers.iter().rev() {
            grid.insert(p, PLAZA, Allies::default());
        }
        assert_eq!(grid.storage.hot.x_mm.as_ptr(), hot_x);
        for p in &peers {
            grid.view_into(p.char_id, &mut history, &mut scratch, &mut rows);
            assert_eq!(rows.len(), REMOTE + 1);
            assert_eq!(rows[0], *p);
            assert_eq!(history.peers.as_ptr(), known);
            assert_eq!(scratch.nearest.as_slice().as_ptr(), heap);
            assert_eq!(scratch.cells.as_ptr(), cells);
            assert_eq!(rows.as_ptr(), buffer);
            for (p, &name) in rows.iter().zip(&names) {
                assert_eq!(p.name.as_ptr(), name);
                assert!(p.name.starts_with('Q'));
                assert_eq!(p.equipment[0], tick);
            }
        }
        storage = grid.recycle();
    }
}

#[test]
fn duplicate_neighbors_never_replace_local_subjects_or_survive_missing_viewers() {
    let me = peer(1, 0, 0);
    let other = peer(2, 1, 0);
    let stale = peer(2, i32::MAX, i32::MIN);
    let mut history = Visibility::default();
    let mut out: Vec<Peer> = Vec::new();
    let mut scratch = AoiScratch::default();
    let mut grid = Grid::default();
    for p in [&me, &other, &stale] {
        grid.insert(p, PLAZA, Allies::default());
    }
    grid.view_into(me.char_id, &mut history, &mut scratch, &mut out);
    assert_eq!(out, [me.clone(), other.clone()]);
    assert_eq!(history.peers, [other.char_id]);
    let mut grid = Grid::rebuild(grid.recycle(), 1);
    grid.insert(&other, PLAZA, Allies::default());
    grid.view_into(me.char_id, &mut history, &mut scratch, &mut out);
    assert!(history.domain.is_none() && history.peers.is_empty() && out.is_empty());
}
