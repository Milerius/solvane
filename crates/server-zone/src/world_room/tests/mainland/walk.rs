use super::*;

// The v13 client can specify the exact generation-bound device instead of
// casting at its pad. Drive the same fight through both command forms.
pub(super) fn turn(frame: &BattleSnapshot) -> Result<Intent> {
    let intent = crate::tests::choose(frame);
    if let (Some(pillar), Intent::CombatCast { spell_slot, gx, gz }) =
        (frame.active_pillar, &intent)
    {
        let pad = kernel::dungeon::bell_pad(pillar);
        assert_eq!((*gx, *gz), (pad.x.try_into()?, pad.y.try_into()?));
        let device = kernel::dungeon::BELL_SOCKETS
            .iter()
            .position(|&p| p == pillar)
            .ok_or("no such device")?;
        return Ok(Intent::Tactics(proto::TacticalIntent::StrikeBell(
            frame.battle_id,
            device.try_into()?,
            *spell_slot,
        )));
    }
    Ok(intent)
}

impl Journey {
    pub(super) async fn walk(&mut self, v: &sim_core::RoomView, cell: kernel::CellCoord) -> Result {
        let WorldPos { x_mm, z_mm, .. } = sim_core::spine::point(cell);
        send(&mut self.room, 1, Intent::MoveTo { x_mm, z_mm }).await;
        let path = v.path(HERO, x_mm, z_mm)?;
        for i in 0..path.len() {
            self.room
                .world
                .resource_mut::<sim_core::FreeWorldClock>()
                .tick |= 1;
            self.room
                .world
                .resource_mut::<sim_core::FreeWorldClock>()
                .tick += 1;
            self.room.advance_walks().await;
            if i + 1 < path.len() {
                let step = self.reader.try_recv()?;
                assert!(
                    matches!(step, Reply::Dungeon(Some(_))),
                    "step {i} to {cell:?}: {step:?}"
                );
            }
        }
        Ok(())
    }
    pub(super) async fn engage(&mut self, v: sim_core::RoomView) -> Result {
        self.walk(&v, v.pack[0].1).await?;
        assert!(matches!(self.reader.try_recv()?, Reply::Dungeon(Some(_))));
        send(
            &mut self.room,
            1,
            Intent::EngagePack {
                run: v.run,
                revision: v.revision,
            },
        )
        .await;
        Ok(())
    }
    async fn revisit(&mut self, paid: &sim_core::RoomView) -> Result {
        // A paid visit may still use the whole spine. The motion journal moves
        // the seat without trying to advance a settled reward transaction.
        self.walk(paid, CellCoord::new(0, 0)).await?;
        let Reply::Dungeon(Some(nave)) = self.reader.try_recv()? else {
            return Err("missing nave".into());
        };
        assert_eq!(
            (nave.flags & 3, nave.unlocked, nave.revision),
            (1, 3, paid.revision)
        );
        assert_eq!(nave.pack, []);
        let db = self.room.accounts.db.clone();
        self.room.drain().await?;
        self.room = FreeWorldActor::new(Accounts::new(db));
        self.reader = connect(&mut self.room).await;
        assert_eq!(self.reader.try_recv()?, Reply::Dungeon(Some(nave.clone())));
        self.walk(&nave, paid.chest.ok_or("no chest")?).await?;
        assert_eq!(self.reader.try_recv()?, Reply::Dungeon(Some(paid.clone())));
        Ok(())
    }

    pub(super) async fn ceremony(&mut self, v: sim_core::RoomView) -> Result {
        // Include discoveries that the drain would otherwise add to the
        // character record in the middle of the reward comparison.
        self.room.checkpoint_socket(1);
        self.room.flush_positions().await;
        let before = self.room.accounts.db.character_sheet(OWNER, HERO).await?;
        let open = Intent::OpenBossChest {
            run: v.run,
            revision: v.revision,
        };
        let chest = v.chest.ok_or("no chest")?;
        if v.players[0].1 != chest {
            self.walk(&v, chest).await?;
            assert!(matches!(self.reader.try_recv()?, Reply::Dungeon(Some(_))));
        }
        for expected in [true, false] {
            send(&mut self.room, 1, open.clone()).await;
            assert!(matches!(self.reader.try_recv()?,Reply::BossLoot{first,..} if first==expected));
            let Reply::Dungeon(Some(frame)) = self.reader.try_recv()? else {
                return Err("chest state missing".into());
            };
            assert_ne!(frame.flags & 32, 0);
            if expected {
                self.revisit(&frame).await?;
            }
        }
        let current = self
            .room
            .world
            .resource::<CombatRoom>()
            .battle(HERO)
            .and_then(|b| b.room_view(HERO))
            .ok_or("lost room")?;
        self.walk(&current, v.door.cell).await?;
        assert_eq!(self.reader.try_recv()?, Reply::Dungeon(None));
        assert_eq!(
            self.room.accounts.db.character_sheet(OWNER, HERO).await?,
            before
        );
        Ok(())
    }
}
