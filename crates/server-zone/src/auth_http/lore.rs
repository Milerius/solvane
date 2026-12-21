//! Public character lore and translations.

use axum::Json;
use kernel::RegionId;
use serde_json::{Value, json};

pub(super) async fn lore() -> Json<Value> {
    Json(json!([
        {
            "id": "Npc_Bellkeeper", "name_key": "npc_bellkeeper", "region": RegionId::Valdoria,
            "dialogue": "Hear that gap between the chimes? The bridge rune lost a beat when the \
                First Chorus shattered. The map in the Guild Shrine will lead you to the First \
                Tuning Fork in the Sunken Root-Cellar beneath the waterfall.",
            "translations": {
                "fr": "Tu entends ce silence entre les carillons ? La rune du pont a perdu un temps quand le Premier Chœur a volé en éclats. La carte du sanctuaire de la Guilde te mènera au premier diapason, dans la cave aux racines engloutie sous la cascade.",
                "es": "¿Oyes el silencio entre las campanadas? La runa del puente perdió un compás cuando se quebró el Primer Coro. El mapa del santuario del gremio te guiará hasta el primer diapasón, en la bodega de raíces sumergida bajo la cascada.",
                "pt": "Ouviu o silêncio entre as badaladas? A runa da ponte perdeu uma batida quando o Primeiro Coro se desfez. O mapa no santuário da guilda vai levar você ao primeiro diapasão, no porão de raízes submerso sob a cachoeira.",
                "ja": "鐘の音の合間に、妙な間があるだろう？ 最初の合唱が砕け散ったとき、橋のルーンが一拍失ったんだ。ギルドの祠の地図をたどれば、滝の下に沈んだ根の貯蔵庫で最初の音叉が見つかるよ。"
            }
        },
        {
            "id": "Npc_Ferrymaster", "name_key": "npc_ferrymaster", "region": RegionId::Solmere,
            "dialogue": "Hold a Tide Pearl to your ear aboard the Suntide Skiff. When the current \
                sings back, we're over the old abbey. The Bell-Heart of Solmere still beats in \
                the Drowned Bell-Crypt below.",
            "translations": {
                "fr": "À bord de l’esquif solaire, porte une perle des marées à ton oreille. Quand le courant te répond en chantant, nous survolons la vieille abbaye. Le cœur de cloche de Solmere bat encore tout au fond de la crypte engloutie.",
                "es": "A bordo del esquife solar, acerca una perla de marea al oído. Cuando la corriente te responda cantando, estaremos sobre la antigua abadía. El corazón de campana de Solmere aún late en la cripta sumergida.",
                "pt": "A bordo do esquife solar, encoste uma pérola das marés no ouvido. Quando a corrente responder cantando, estaremos sobre a antiga abadia. O coração de sino de Solmere ainda bate na cripta submersa.",
                "ja": "陽潮の小舟に乗ったら、潮の真珠を耳に当ててごらん。流れが歌で応えたら、そこが古い修道院の真上だ。ソルメールの鐘の心臓は、今も水没した鐘の地下聖堂で脈打っているよ。"
            }
        },
        {
            "id": "Npc_GroveArchivist", "name_key": "npc_archivist", "region": RegionId::Aethelwood,
            "dialogue": "The day the Archon tried to hold a single note forever, our stones forgot \
                how to fall. Take an Amber Shard up the spiral Watchtower. From there you can see \
                the Hollow Canopy Spire among the floating monoliths.",
            "translations": {
                "fr": "Le jour où l’Archonte a voulu tenir une seule note pour toujours, nos pierres ont oublié comment tomber. Emporte un éclat d’ambre au sommet de la tour de guet en spirale. Tu verras la flèche de la canopée creuse entre les monolithes flottants.",
                "es": "El día que el arconte intentó sostener una sola nota para siempre, nuestras piedras olvidaron cómo caer. Sube a la atalaya en espiral con una esquirla de ámbar. Desde allí verás la aguja de la copa hueca entre los monolitos flotantes.",
                "pt": "No dia em que o arconte tentou sustentar uma única nota para sempre, nossas pedras esqueceram como cair. Leve um fragmento de âmbar até o alto da torre de vigia em espiral. De lá se vê a agulha da copa oca entre os monólitos flutuantes.",
                "ja": "執政官がたった一つの音を永遠に響かせようとした日、ここの石は落ち方を忘れたの。琥珀のかけらを持って、らせんの見張り塔を登ってみて。浮かぶ巨石の間に、空洞の樹冠の尖塔が見えるわ。"
            }
        }
    ]))
}
