//! Shared appearance presets and dye tables.
pub use kernel::dye_catalog::*;

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::{CharacterAppearance, ClassId, DyePalette};

    #[test]
    fn starter_records_match_the_order_presets_and_round_trip() {
        let fixtures = [
            [0, 0, 0, 0, 0, 0x0D, 0x01, 0x1A, 0x15, 0, 0, 0],
            [1, 0, 2, 7, 3, 0x0F, 0x3F, 0x22, 0x15, 1, 3, 2],
            [2, 0, 0, 0, 0, 0x18, 0x09, 0x12, 0x0C, 0, 0, 0],
            [3, 0, 0, 0, 0, 0x14, 0x3A, 0x03, 0x18, 0, 0, 0],
            [4, 1, 2, 3, 0, 0x06, 0x0C, 0x19, 0x2A, 1, 0, 2],
            [5, 0, 0, 0, 0, 0x1D, 0x16, 0x23, 0x34, 0, 0, 0],
            [6, 0, 0, 0, 0, 0x0A, 0x1F, 0x10, 0x13, 0, 0, 0],
            [7, 0, 0, 0, 0, 0x1B, 0x3C, 0x31, 0x0B, 0, 0, 0],
        ];
        for bytes in fixtures {
            let look = default_appearance(ClassId(bytes[0]));
            assert_eq!(look.to_bytes(), bytes);
            assert_eq!(CharacterAppearance::from_bytes(look.to_bytes()), Some(look));
        }
    }

    #[test]
    fn upper_bound_record_round_trips_and_selects_the_last_swatches() -> Result<(), &'static str> {
        let bytes = [7, 1, 5, 7, 3, 0x1F, 0x3F, 0x3F, 0x3F, 2, 3, 3];
        let look = CharacterAppearance::from_bytes(bytes).ok_or("rejected upper bound")?;
        assert_eq!(look.to_bytes(), bytes);
        assert_eq!(
            resolve_dye_rgb(look.dyes),
            [
                SKIN_SWATCHES[31],
                HAIR_SWATCHES[63],
                PRIMARY_SWATCHES[63],
                ACCENT_SWATCHES[63],
            ]
        );
        Ok(())
    }

    #[test]
    fn every_swatch_matches_the_design_table() -> Result<(), &'static str> {
        let catalog = include_str!("../../../docs/design/MYSTIC_8_CLASSES_CATALOG.md");
        let (_, lookup) = catalog
            .split_once("### Swatch lookup")
            .ok_or("missing swatches")?;
        let (table, _) = lookup
            .split_once("### Order presets")
            .ok_or("missing presets")?;
        let colors: Vec<_> = table
            .lines()
            .filter(|line| line.starts_with("| "))
            .flat_map(|line| {
                line.split('|')
                    .filter_map(|cell| cell.split_once('#').map(|(_, hex)| hex.trim()))
            })
            .collect();
        let mut actual = Vec::new();
        for i in 0..64 {
            for table in [
                &SKIN_SWATCHES[..],
                &HAIR_SWATCHES,
                &PRIMARY_SWATCHES,
                &ACCENT_SWATCHES,
            ] {
                if let Some([r, g, b]) = table.get(i) {
                    actual.push(format!("{r:02X}{g:02X}{b:02X}"));
                }
            }
        }
        assert_eq!(actual, colors);
        Ok(())
    }

    #[test]
    fn preview_clamps_each_zone_and_decodes_both_srgb_segments() {
        let dyes = DyePalette {
            skin: 32,
            hair: 255,
            primary: 26,
            accent: 64,
        };
        assert_eq!(
            resolve_dye_rgb(dyes),
            [
                [0x37, 0x22, 0x1F],
                [0xFF, 0xF5, 0xCB],
                [0x04, 0x85, 0x8A],
                [255; 3],
            ]
        );
        let linear = resolve_dye_linear(dyes);
        assert!((linear[2][0] - 0.001_214_108).abs() < 1e-7);
        assert!((linear[2][1] - 0.234_550_58).abs() < 1e-6);
        assert!((linear[3][2] - 1.0).abs() < f32::EPSILON);
    }
}
