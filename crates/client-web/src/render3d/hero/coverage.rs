//! Half-open triangle spans for the Courier hair islands in each draw.
//! Verified against the shipped GLBs and dye masks by `test/coverage.mjs`.
//! Skip whole connected panels in both passes, including unpainted tips.

pub(super) fn hair(class: usize, primitive: usize) -> &'static [(i32, i32)] {
    match (class, primitive) {
        (0, 0) => &[(1760, 2538)],
        (1, 0) => &[(2270, 2954)],
        (1, 1) => &[(680, 776)],
        (2, 0) => &[(1424, 2258), (2426, 2956)],
        (3, 0) => &[(1424, 2140), (2188, 2668), (2716, 3306)],
        (4, 0) => &[(0, 270), (1732, 2012), (2178, 2458), (3934, 4774)],
        (6, 0) => &[(2656, 4816)],
        _ => &[],
    }
}
