//! Authoritative directory shared by persistence and the realm selection API.

/// Home realm of characters saved before realm selection was introduced.
pub const DEFAULT_REALM_ID: &str = "orelia";

/// Public realm metadata. Live occupancy comes from the world actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct RealmInfo {
    /// Stable identifier stored with each character.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// Hosting region.
    pub region: &'static str,
    /// Gameplay rules.
    pub ruleset: &'static str,
    /// Service availability.
    pub status: &'static str,
    /// Suggested for new accounts.
    pub recommended: bool,
    /// Localization key for the realm description.
    pub desc_key: &'static str,
}

/// Realms in directory display order.
pub const REALMS: [RealmInfo; 3] = [
    RealmInfo {
        id: DEFAULT_REALM_ID,
        name: "Orelia",
        region: "EU-West",
        ruleset: "classic",
        status: "online",
        recommended: true,
        desc_key: "realm_orelia_desc",
    },
    RealmInfo {
        id: "vespera",
        name: "Vespera",
        region: "NA-East",
        ruleset: "pioneer",
        status: "online",
        recommended: false,
        desc_key: "realm_vespera_desc",
    },
    RealmInfo {
        id: "kaelis",
        name: "Kaelis",
        region: "Asia-Pacific",
        ruleset: "classic",
        status: "online",
        recommended: false,
        desc_key: "realm_kaelis_desc",
    },
];

/// Looks up a canonical, case-sensitive realm identifier.
pub fn find_realm(id: &str) -> Option<&'static RealmInfo> {
    REALMS.iter().find(|realm| realm.id == id)
}
