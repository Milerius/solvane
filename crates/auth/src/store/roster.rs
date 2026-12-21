//! Character creation, selection, editing and deletion within a realm.

use super::{
    Account, AccountStore, Character, MAX_CHARACTERS_PER_REALM, StoreError,
    character::default_level,
};
use crate::{AllocatedStats, DEFAULT_REALM_ID, find_realm, items::initial_inventory};
use kernel::{
    AccountId, CharId, CharacterAppearance, EquipmentLoadout, dye_catalog::default_equipment,
};
use std::collections::BTreeMap;

pub(super) fn validate_name(name: &str) -> Result<(), StoreError> {
    if name.is_empty() || name.chars().take(21).count() > 20 || name.chars().any(char::is_control) {
        return Err(StoreError::InvalidName);
    }
    Ok(())
}

fn validate_appearance(bytes: [u8; 12]) -> Result<CharacterAppearance, StoreError> {
    CharacterAppearance::from_bytes(bytes).ok_or(StoreError::InvalidAppearance)
}

impl Account {
    fn check_unique_name(
        &self,
        realm: &str,
        name: &str,
        editing: Option<CharId>,
    ) -> Result<(), StoreError> {
        let key = name.trim().to_lowercase();
        if self.characters.iter().any(|c| {
            c.realm_id == realm && Some(c.id) != editing && c.name.trim().to_lowercase() == key
        }) {
            return Err(StoreError::NameTaken);
        }
        Ok(())
    }
}

impl AccountStore {
    /// Returns the original ID on retry, even after a rename, new look or upgrade.
    /// Only the first successful creation reserves the request ID.
    pub fn create_character(
        &mut self,
        account_id: AccountId,
        request_id: u64,
        name: &str,
        appearance: impl Into<[u8; 12]>,
    ) -> Result<CharId, StoreError> {
        self.create_character_with_equipment(account_id, request_id, name, appearance, None)
    }

    /// Create once, applying the class preset when the caller supplied no loadout.
    pub fn create_character_with_equipment(
        &mut self,
        account_id: AccountId,
        request_id: u64,
        name: &str,
        appearance: impl Into<[u8; 12]>,
        equipment_bytes: Option<[u8; 4]>,
    ) -> Result<CharId, StoreError> {
        if let Some(&id) = self
            .by_request
            .get(&(account_id, DEFAULT_REALM_ID, request_id))
        {
            return Ok(id);
        }
        let equipment = equipment_bytes
            .map(EquipmentLoadout::try_from)
            .transpose()
            .map_err(|_| StoreError::InvalidAppearance)?;
        self.create_character_in_realm(
            account_id,
            request_id,
            DEFAULT_REALM_ID,
            name,
            appearance,
            equipment,
        )
    }

    /// Create once per account, realm and request, validating all catalog selections.
    pub fn create_character_in_realm(
        &mut self,
        account_id: AccountId,
        request_id: u64,
        realm_id: &str,
        name: &str,
        appearance: impl Into<[u8; 12]>,
        equipment: Option<EquipmentLoadout>,
    ) -> Result<CharId, StoreError> {
        if let Some(&id) = self.by_request.get(&(account_id, realm_id, request_id)) {
            return Ok(id);
        }
        let realm = find_realm(realm_id).ok_or(StoreError::UnknownRealm)?;
        let account = self
            .accounts
            .get_mut(&account_id)
            .ok_or(StoreError::UnknownAccount)?;
        let count = account
            .characters
            .iter()
            .filter(|c| c.realm_id == realm.id)
            .count();
        if count >= MAX_CHARACTERS_PER_REALM {
            return Err(StoreError::RosterFull);
        }
        validate_name(name)?;
        let appearance = validate_appearance(appearance.into())?;
        let equipment = equipment.unwrap_or_else(|| default_equipment(appearance.class));
        if !sim_math::is_valid_equipment_bytes(equipment.to_bytes()) {
            return Err(StoreError::InvalidAppearance);
        }
        account.check_unique_name(realm.id, name, None)?;
        let id = CharId(
            self.last_char_id
                .checked_add(1)
                .ok_or(StoreError::IdExhausted)?,
        );
        account.characters.push(Character {
            id,
            request_id,
            realm_id: realm.id.to_owned(),
            name: name.to_owned(),
            appearance,
            equipment_bytes: equipment.to_bytes(),
            allocated_stats: AllocatedStats::default(),
            inventory: initial_inventory(appearance.class, equipment.to_bytes()),
            milestones: BTreeMap::new(),
            level: default_level(),
            xp: 0,
            kamas: 0,
            seals: [0; 3],
            unlocked_charms: Vec::new(),
            processed_txs: Vec::new(),
            craft_receipts: BTreeMap::new(),
        });
        account.active_char_by_realm.insert(realm.id.to_owned(), id);
        self.by_request
            .insert((account_id, realm.id, request_id), id);
        self.last_char_id = id.0;
        Ok(id)
    }

    /// Select an owned character and switch to its home realm.
    pub fn select_character(
        &mut self,
        account_id: AccountId,
        char_id: CharId,
    ) -> Result<CharId, StoreError> {
        let (account, index) = self.character_slot(account_id, char_id)?;
        let realm = account.characters[index].realm_id.clone();
        account.preferred_realm = Some(realm.clone());
        account.active_char_by_realm.insert(realm, char_id);
        Ok(char_id)
    }

    /// Delete an owned character after an exact, case-sensitive name confirmation.
    pub fn delete_character(
        &mut self,
        account_id: AccountId,
        char_id: CharId,
        confirm_name: &str,
    ) -> Result<(), StoreError> {
        let (account, index) = self.character_slot(account_id, char_id)?;
        let hero = &account.characters[index];
        if confirm_name.trim() != hero.name.trim() {
            return Err(StoreError::NameMismatch);
        }
        let realm = find_realm(&hero.realm_id).ok_or(StoreError::UnknownRealm)?;
        let removed = account.characters.remove(index);
        account.highest_deleted_char_id = account.highest_deleted_char_id.max(Some(char_id));
        if account.active_char_by_realm.get(realm.id) == Some(&char_id) {
            if let Some(last) = account.characters.iter().rfind(|c| c.realm_id == realm.id) {
                account
                    .active_char_by_realm
                    .insert(removed.realm_id, last.id);
            } else {
                account.active_char_by_realm.remove(realm.id);
            }
        }
        self.by_request
            .remove(&(account_id, realm.id, removed.request_id));
        Ok(())
    }

    fn character_slot(
        &mut self,
        account_id: AccountId,
        char_id: CharId,
    ) -> Result<(&mut Account, usize), StoreError> {
        let account = self
            .accounts
            .get_mut(&account_id)
            .ok_or(StoreError::UnknownAccount)?;
        let index = account
            .characters
            .iter()
            .position(|c| c.id == char_id)
            .ok_or(StoreError::UnknownCharacter)?;
        Ok((account, index))
    }

    pub(super) fn character_mut(
        &mut self,
        account_id: AccountId,
        char_id: CharId,
    ) -> Result<&mut Character, StoreError> {
        let (account, index) = self.character_slot(account_id, char_id)?;
        Ok(&mut account.characters[index])
    }

    /// Replaces only the display name of a character owned by this account.
    pub fn rename_character(
        &mut self,
        account_id: AccountId,
        char_id: CharId,
        name: &str,
    ) -> Result<(), StoreError> {
        let (account, index) = self.character_slot(account_id, char_id)?;
        validate_name(name)?;
        account.check_unique_name(&account.characters[index].realm_id, name, Some(char_id))?;
        name.clone_into(&mut account.characters[index].name);
        Ok(())
    }

    /// Revalidates all twelve selections even when given a constructed kernel value.
    pub fn update_appearance(
        &mut self,
        account_id: AccountId,
        char_id: CharId,
        appearance: impl Into<[u8; 12]>,
    ) -> Result<(), StoreError> {
        let character = self.character_mut(account_id, char_id)?;
        character.appearance = validate_appearance(appearance.into())?;
        Ok(())
    }

    /// Replace all four slots together after validating the owner and every index.
    pub fn update_equipment(
        &mut self,
        account_id: AccountId,
        char_id: CharId,
        bytes: [u8; 4],
    ) -> Result<(), StoreError> {
        let character = self.character_mut(account_id, char_id)?;
        let gear = EquipmentLoadout::from_bytes(bytes).ok_or(StoreError::InvalidAppearance)?;
        character.equipment_bytes = gear.to_bytes();
        Ok(())
    }
}
