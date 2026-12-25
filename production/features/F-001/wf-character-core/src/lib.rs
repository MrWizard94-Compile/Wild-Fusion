pub mod interaction;
pub mod movement;

pub use interaction::{
    ActivationMode, BindingSlot, InputAction, InputBindingProfile, InteractableTarget,
    InteractionDenial, InteractionIntent, InteractionReceipt, InteractionRouter, RemapError,
};
pub use movement::{
    tick_dt_ms, AuthoritativeMovementServer, CharacterState, MoveInputCommand, MovementDenial,
    MovementReceipt, PosMm, PredictedClientBuffer, ALLOWED_APPEARANCE_VARIANTS, CHARACTER_HEIGHT_MM,
    CHARACTER_ID, GRAVITY_MM_PER_SEC2, HEALTH_MAX, HOTBAR_SLOTS_MAX, INTERACTION_RANGE_MM,
    INVENTORY_SLOTS_MAX, JUMP_IMPULSE_MM_PER_SEC, JUMP_STAMINA_COST_MILLI, M6_ACTIVE_CLIPS,
    M7_DISALLOWED_CLIPS, RECOVERY_DELAY_MS, SPRINT_DRAIN_MILLI_PER_SEC, SPRINT_MM_PER_SEC,
    STAMINA_MAX_MILLI, STAMINA_REGEN_MILLI_PER_SEC, TICK_HZ, WALK_MM_PER_SEC, WORLD_EXTENT_MM,
};

#[cfg(test)]
mod tests {
    use super::*;
    use wf_authority_core::permissions::{Capability, PermissionRegistry, RoleTier};

    fn make_cmd(
        seq: u64,
        req: &str,
        session: &wf_authority_core::identity::AuthSession,
        dx_mm: i64,
        dy_mm: i64,
        sprint: bool,
        jump: bool,
    ) -> MoveInputCommand {
        MoveInputCommand {
            seq,
            request_id: req.to_string(),
            player_id: session.player_id.clone(),
            session_id: session.session_id.clone(),
            session_token: session.token_mac.clone(),
            dx_mm,
            dy_mm,
            sprint,
            jump,
            claimed_veteran_speed_bonus_bps: 0,
            claimed_cosmetic_bonus_bps: 0,
            claimed_inventory_slots: None,
            claimed_hotbar_slots: None,
            claimed_early_feature: None,
            claimed_inventory_grant: None,
        }
    }

    #[test]
    fn legal_walk_sprint_jump_and_stamina_bounds() {
        let mut srv = AuthoritativeMovementServer::new(1001, "f001-secret");
        let (sess, initial) = srv
            .spawn_player("p1", "s1", "appearance.frontier_a", 128_000, 128_000)
            .unwrap();
        let mut pred = PredictedClientBuffer::new(&initial);

        // 30 ticks of legal walking (1000 ms => ~3500 mm)
        for i in 1..=30u64 {
            let dt = tick_dt_ms(i - 1) as i64;
            let step = (WALK_MM_PER_SEC * dt) / 1_000;
            let next_x = pred.predicted_pos_mm.x_mm + step;
            let gz = srv.ground_z_mm(next_x, pred.predicted_pos_mm.y_mm);
            pred.predict_move(i, step, 0, gz);
            let r = srv.apply_move(&make_cmd(i, &format!("walk-{}", i), &sess, step, 0, false, false));
            assert!(r.accepted);
            assert_eq!(r.confirmed_stamina_milli, STAMINA_MAX_MILLI);
            pred.reconcile(srv.characters.get("p1").unwrap());
        }
        assert_eq!(pred.misprediction_snaps, 0);

        // Sprint 60 ticks (2 seconds => drains 24_000 milli-stamina -> 76_000)
        for i in 31..=90u64 {
            let dt = tick_dt_ms(i - 1) as i64;
            let step = (SPRINT_MM_PER_SEC * dt) / 1_000;
            let r = srv.apply_move(&make_cmd(i, &format!("sprint-{}", i), &sess, step, 0, true, false));
            assert!(r.accepted);
            assert!(r.confirmed_stamina_milli >= 0 && r.confirmed_stamina_milli <= STAMINA_MAX_MILLI);
        }
        let after_sprint = srv.characters.get("p1").unwrap().stamina_milli;
        assert!(after_sprint < STAMINA_MAX_MILLI && after_sprint >= 75_000);

        // Jump once, then air-jump rejected
        let r_jump = srv.apply_move(&make_cmd(91, "jump-1", &sess, 0, 0, false, true));
        assert!(r_jump.accepted);
        assert!(!r_jump.confirmed_grounded);

        let r_air = srv.apply_move(&make_cmd(92, "jump-air", &sess, 0, 0, false, true));
        assert!(!r_air.accepted);
        assert_eq!(r_air.denial, Some(MovementDenial::AirJumpDenied));
    }

    #[test]
    fn rejects_velocity_envelope_and_rc_r_093_violations_without_mutation() {
        let mut srv = AuthoritativeMovementServer::new(1001, "f001-secret");
        let (sess, init) = srv
            .spawn_player("p1", "s1", "appearance.frontier_b", 128_000, 128_000)
            .unwrap();
        let before = init.canonical_sha256();

        // Speed hack
        let r_speed = srv.apply_move(&make_cmd(1, "speed-hack", &sess, 5_000, 0, true, false));
        assert!(!r_speed.accepted);
        assert!(matches!(r_speed.denial, Some(MovementDenial::SpeedExceedsEnvelope { .. })));

        // Veteran stat bypass
        let mut vet = make_cmd(2, "vet-bypass", &sess, 100, 0, false, false);
        vet.claimed_veteran_speed_bonus_bps = 1500;
        assert_eq!(
            srv.apply_move(&vet).denial,
            Some(MovementDenial::VeteranStatBypassRejected)
        );

        // Invalid capacity
        let mut cap = make_cmd(3, "inv-cap", &sess, 100, 0, false, false);
        cap.claimed_inventory_slots = Some(48);
        assert_eq!(
            srv.apply_move(&cap).denial,
            Some(MovementDenial::InvalidCapacityRejected)
        );

        // Disallowed M7 feature
        let mut early = make_cmd(4, "m7-veh", &sess, 100, 0, false, false);
        early.claimed_early_feature = Some("vehicle.mount".to_string());
        assert_eq!(
            srv.apply_move(&early).denial,
            Some(MovementDenial::DisallowedEarlyFeatureRejected(
                "vehicle.mount".to_string()
            ))
        );

        // Client speculative inventory grant blocked
        let mut grant = make_cmd(5, "spec-grant", &sess, 100, 0, false, false);
        grant.claimed_inventory_grant = Some(("resource.iron_ore".to_string(), 99));
        assert_eq!(
            srv.apply_move(&grant).denial,
            Some(MovementDenial::ClientPredictionCannotGrantInventory)
        );

        assert_eq!(srv.characters.get("p1").unwrap().canonical_sha256(), before);
    }

    #[test]
    fn interaction_range_remap_stale_permission_and_reconnect() {
        let mut srv = AuthoritativeMovementServer::new(1001, "f001-secret");
        let (sess1, st1) = srv
            .spawn_player("p1", "s1", "appearance.frontier_a", 128_000, 128_000)
            .unwrap();
        let (sess2, _st2) = srv
            .spawn_player("p2", "s2", "appearance.frontier_c", 129_000, 128_000)
            .unwrap();

        let mut perms = PermissionRegistry::default();
        perms.set_role("p1", RoleTier::Owner);
        perms.set_role("p2", RoleTier::Unauthorized);

        let mut router = InteractionRouter::new("f001-secret", perms);
        router.register_target(InteractableTarget {
            target_id: "bench-01".to_string(),
            label: "Starter Workbench".to_string(),
            pos_mm: PosMm {
                x_mm: st1.pos_mm.x_mm + 2_000,
                y_mm: st1.pos_mm.y_mm,
                z_mm: st1.pos_mm.z_mm,
            },
            revision: 1,
            required_capability: Capability::MachineOperate,
            interaction_count: 0,
            m6_scoped: true,
        });
        router.register_target(InteractableTarget {
            target_id: "far-crate".to_string(),
            label: "Far Storage".to_string(),
            pos_mm: PosMm {
                x_mm: st1.pos_mm.x_mm + 5_000,
                y_mm: st1.pos_mm.y_mm,
                z_mm: st1.pos_mm.z_mm,
            },
            revision: 1,
            required_capability: Capability::InventoryView,
            interaction_count: 0,
            m6_scoped: true,
        });

        let mut profile = InputBindingProfile::default_m6();
        // Keybind conflict blocked
        assert!(matches!(
            profile.remap_primary(InputAction::Interact, "KeyW"),
            Err(RemapError::KeybindConflict { .. })
        ));
        // Legal remap succeeds and both primary (KeyR) and alternate (KeyF) work
        profile.remap_primary(InputAction::Interact, "KeyR").unwrap();
        assert_eq!(profile.resolve_key("KeyR"), Some(InputAction::Interact));
        assert_eq!(profile.resolve_key("KeyF"), Some(InputAction::Interact));

        // Legal interact using remapped key
        let r_ok = router.submit_interaction(
            &srv,
            &profile,
            &InteractionIntent {
                request_id: "int-1".to_string(),
                player_id: "p1".to_string(),
                session_id: sess1.session_id.clone(),
                session_token: sess1.token_mac.clone(),
                key_code: "KeyR".to_string(),
                target_id: "bench-01".to_string(),
                expected_revision: 1,
            },
        );
        assert!(r_ok.accepted);
        assert_eq!(r_ok.target_revision_after, 2);

        let world_before_denials = router.world_sha256();
        // Stale revision rejected
        let r_stale = router.submit_interaction(
            &srv,
            &profile,
            &InteractionIntent {
                request_id: "int-stale".to_string(),
                player_id: "p1".to_string(),
                session_id: sess1.session_id.clone(),
                session_token: sess1.token_mac.clone(),
                key_code: "KeyF".to_string(),
                target_id: "bench-01".to_string(),
                expected_revision: 1,
            },
        );
        assert!(matches!(
            r_stale.denial,
            Some(InteractionDenial::StaleTargetRevision { .. })
        ));

        // Out of range rejected
        let r_far = router.submit_interaction(
            &srv,
            &profile,
            &InteractionIntent {
                request_id: "int-far".to_string(),
                player_id: "p1".to_string(),
                session_id: sess1.session_id.clone(),
                session_token: sess1.token_mac.clone(),
                key_code: "KeyR".to_string(),
                target_id: "far-crate".to_string(),
                expected_revision: 1,
            },
        );
        assert!(matches!(r_far.denial, Some(InteractionDenial::OutOfRange { .. })));

        // Unauthorized rejected
        let r_unauth = router.submit_interaction(
            &srv,
            &profile,
            &InteractionIntent {
                request_id: "int-unauth".to_string(),
                player_id: "p2".to_string(),
                session_id: sess2.session_id.clone(),
                session_token: sess2.token_mac.clone(),
                key_code: "KeyR".to_string(),
                target_id: "bench-01".to_string(),
                expected_revision: 2,
            },
        );
        assert_eq!(r_unauth.denial, Some(InteractionDenial::PermissionDenied));
        assert_eq!(router.world_sha256(), world_before_denials);

        // Disconnect rejects interaction; reconnect restores consistent state
        srv.disconnect_player("p1", "s1");
        let r_disc = router.submit_interaction(
            &srv,
            &profile,
            &InteractionIntent {
                request_id: "int-disc".to_string(),
                player_id: "p1".to_string(),
                session_id: sess1.session_id.clone(),
                session_token: sess1.token_mac.clone(),
                key_code: "KeyR".to_string(),
                target_id: "bench-01".to_string(),
                expected_revision: 2,
            },
        );
        assert_eq!(r_disc.denial, Some(InteractionDenial::SessionDisconnected));

        let (sess1_re, st_re) = srv.reconnect_player("p1", "s1-re").unwrap();
        assert_eq!(st_re.pos_mm, st1.pos_mm);
        let r_alt = router.submit_interaction(
            &srv,
            &profile,
            &InteractionIntent {
                request_id: "int-alt".to_string(),
                player_id: "p1".to_string(),
                session_id: sess1_re.session_id,
                session_token: sess1_re.token_mac,
                key_code: "KeyF".to_string(),
                target_id: "bench-01".to_string(),
                expected_revision: 2,
            },
        );
        assert!(r_alt.accepted);
        assert_eq!(r_alt.target_revision_after, 3);
    }
}
