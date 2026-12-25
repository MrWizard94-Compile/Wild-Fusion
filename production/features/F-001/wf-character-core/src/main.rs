use serde::Serialize;
use wf_architecture_contracts::CanonicalHasher;
use wf_authority_core::permissions::{Capability, PermissionRegistry, RoleTier};
use wf_character_core::{
    tick_dt_ms, ActivationMode, AuthoritativeMovementServer, InputAction, InputBindingProfile,
    InteractableTarget, InteractionDenial, InteractionIntent, InteractionRouter, MoveInputCommand,
    MovementDenial, PosMm, PredictedClientBuffer, RemapError, CHARACTER_HEIGHT_MM, CHARACTER_ID,
    HOTBAR_SLOTS_MAX, INTERACTION_RANGE_MM, INVENTORY_SLOTS_MAX, M6_ACTIVE_CLIPS,
    M7_DISALLOWED_CLIPS, SPRINT_MM_PER_SEC, STAMINA_MAX_MILLI, WALK_MM_PER_SEC,
};

#[derive(Serialize)]
struct F001ScenarioReport {
    schema_version: &'static str,
    work_package: &'static str,
    character_id: &'static str,
    character_height_mm: i64,
    m6_active_clips: usize,
    m7_disallowed_clips: usize,
    inventory_slots: u32,
    hotbar_slots: u32,
    interaction_range_mm: i64,
    walk_ticks_accepted: u64,
    walk_distance_mm: i64,
    sprint_ticks_accepted: u64,
    sprint_min_stamina_milli: i64,
    sprint_exhaustion_rejected: bool,
    regen_ticks_completed: u64,
    regen_final_stamina_milli: i64,
    jump_accepted: bool,
    air_jump_denied: bool,
    landed_grounded: bool,
    speed_hack_denied: bool,
    teleport_denied: bool,
    out_of_bounds_denied: bool,
    veteran_bypass_denied: bool,
    cosmetic_advantage_denied: bool,
    invalid_capacity_denied: bool,
    early_m7_feature_denied: bool,
    speculative_inventory_grant_denied: bool,
    idempotent_replay_exact: bool,
    prediction_misprediction_snaps: u64,
    reconnect_position_preserved: bool,
    reconnect_epoch_after: u64,
    keybind_conflict_blocked: bool,
    remap_primary_accepted: bool,
    alternate_binding_accepted: bool,
    toggle_sprint_mode_supported: bool,
    focus_ring_cycled_all: bool,
    legal_interaction_accepted: bool,
    stale_target_denied: bool,
    out_of_range_denied: bool,
    unauthorized_denied: bool,
    disconnected_denied: bool,
    out_of_scope_target_denied: bool,
    world_unchanged_across_all_denials: bool,
    final_character_sha256: String,
    final_interaction_world_sha256: String,
    scenario_digest_sha256: String,
}

fn cmd(
    seq: u64,
    req: &str,
    player_id: &str,
    session_id: &str,
    token: &str,
    dx_mm: i64,
    dy_mm: i64,
    sprint: bool,
    jump: bool,
) -> MoveInputCommand {
    MoveInputCommand {
        seq,
        request_id: req.to_string(),
        player_id: player_id.to_string(),
        session_id: session_id.to_string(),
        session_token: token.to_string(),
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

fn main() {
    let mut srv = AuthoritativeMovementServer::new(6001, "wf-f001-session-secret");
    let (sess1, init1) = srv
        .spawn_player("player_alpha", "sess_alpha_1", "appearance.frontier_a", 128_000, 128_000)
        .expect("spawn alpha");

    let mut pred = PredictedClientBuffer::new(&init1);
    let mut seq = 0u64;

    // 1. Walk 30 ticks (1.0s => ~3500 mm)
    let start_x = init1.pos_mm.x_mm;
    let mut walk_ticks_accepted = 0u64;
    for _ in 0..30 {
        seq += 1;
        let dt = tick_dt_ms(srv.characters["player_alpha"].tick) as i64;
        let step = (WALK_MM_PER_SEC * dt) / 1_000;
        let next_x = pred.predicted_pos_mm.x_mm + step;
        let gz = srv.ground_z_mm(next_x, pred.predicted_pos_mm.y_mm);
        pred.predict_move(seq, step, 0, gz);
        let r = srv.apply_move(&cmd(
            seq,
            &format!("m-walk-{}", seq),
            "player_alpha",
            &sess1.session_id,
            &sess1.token_mac,
            step,
            0,
            false,
            false,
        ));
        assert!(r.accepted);
        walk_ticks_accepted += 1;
        pred.reconcile(&srv.characters["player_alpha"]);
    }
    let walk_distance_mm = srv.characters["player_alpha"].pos_mm.x_mm - start_x;

    // 2. Sprint until exhaustion (~8.33s => 250 ticks) and verify clamping + exhaustion rejection
    let mut sprint_ticks_accepted = 0u64;
    let mut sprint_min_stamina = STAMINA_MAX_MILLI;
    let mut sprint_exhaustion_rejected = false;
    for _ in 0..260 {
        seq += 1;
        let dt = tick_dt_ms(srv.characters["player_alpha"].tick) as i64;
        let step = (SPRINT_MM_PER_SEC * dt) / 1_000;
        let r = srv.apply_move(&cmd(
            seq,
            &format!("m-sprint-{}", seq),
            "player_alpha",
            &sess1.session_id,
            &sess1.token_mac,
            step,
            0,
            true,
            false,
        ));
        assert!(r.confirmed_stamina_milli >= 0 && r.confirmed_stamina_milli <= STAMINA_MAX_MILLI);
        if r.confirmed_stamina_milli < sprint_min_stamina {
            sprint_min_stamina = r.confirmed_stamina_milli;
        }
        if r.accepted {
            sprint_ticks_accepted += 1;
            pred.reconcile(&srv.characters["player_alpha"]);
        } else if r.denial == Some(MovementDenial::StaminaExhaustedForSprint) {
            sprint_exhaustion_rejected = true;
            break;
        }
    }

    // 3. Wait recovery delay (2s = 60 ticks) + regen (~7s = 210 ticks) => stamina returns to 100_000
    let mut regen_ticks_completed = 0u64;
    for _ in 0..280 {
        seq += 1;
        let r = srv.apply_move(&cmd(
            seq,
            &format!("m-regen-{}", seq),
            "player_alpha",
            &sess1.session_id,
            &sess1.token_mac,
            0,
            0,
            false,
            false,
        ));
        assert!(r.accepted);
        regen_ticks_completed += 1;
        pred.reconcile(&srv.characters["player_alpha"]);
    }
    let regen_final_stamina_milli = srv.characters["player_alpha"].stamina_milli;

    // 4. Jump, reject air jump, then land cleanly
    seq += 1;
    let r_jump = srv.apply_move(&cmd(
        seq,
        "m-jump",
        "player_alpha",
        &sess1.session_id,
        &sess1.token_mac,
        0,
        0,
        false,
        true,
    ));
    let jump_accepted = r_jump.accepted && !r_jump.confirmed_grounded;

    seq += 1;
    let r_air = srv.apply_move(&cmd(
        seq,
        "m-air-jump",
        "player_alpha",
        &sess1.session_id,
        &sess1.token_mac,
        0,
        0,
        false,
        true,
    ));
    let air_jump_denied = !r_air.accepted && r_air.denial == Some(MovementDenial::AirJumpDenied);

    for _ in 0..40 {
        seq += 1;
        let r = srv.apply_move(&cmd(
            seq,
            &format!("m-fall-{}", seq),
            "player_alpha",
            &sess1.session_id,
            &sess1.token_mac,
            0,
            0,
            false,
            false,
        ));
        assert!(r.accepted);
        if r.confirmed_grounded {
            break;
        }
    }
    let landed_grounded = srv.characters["player_alpha"].grounded;

    // 5. Negative controls (all must leave state identical!)
    let pre_neg_sha = srv.characters["player_alpha"].canonical_sha256();
    let pre_neg_pos = srv.characters["player_alpha"].pos_mm;

    // Speculative client misprediction snap check
    pred.predict_move(seq + 1, 9_999, 0, pre_neg_pos.z_mm);
    let r_speed = srv.apply_move(&cmd(
        seq + 1,
        "neg-speed",
        "player_alpha",
        &sess1.session_id,
        &sess1.token_mac,
        9_999,
        0,
        true,
        false,
    ));
    let speed_hack_denied =
        !r_speed.accepted && matches!(r_speed.denial, Some(MovementDenial::SpeedExceedsEnvelope { .. }));
    pred.reconcile(&srv.characters["player_alpha"]);

    let r_tp = srv.apply_move(&cmd(
        seq + 2,
        "neg-tp",
        "player_alpha",
        &sess1.session_id,
        &sess1.token_mac,
        500_000,
        0,
        false,
        false,
    ));
    let teleport_denied = !r_tp.accepted;

    // Out-of-bounds spawn denied
    let out_of_bounds_denied = srv
        .spawn_player("oob", "s-oob", "appearance.frontier_a", 2_000_000, 0)
        .is_err();

    let mut vet_cmd = cmd(seq + 3, "neg-vet", "player_alpha", &sess1.session_id, &sess1.token_mac, 50, 0, false, false);
    vet_cmd.claimed_veteran_speed_bonus_bps = 2000;
    let veteran_bypass_denied = srv.apply_move(&vet_cmd).denial == Some(MovementDenial::VeteranStatBypassRejected);

    let mut cos_cmd = cmd(seq + 4, "neg-cos", "player_alpha", &sess1.session_id, &sess1.token_mac, 50, 0, false, false);
    cos_cmd.claimed_cosmetic_bonus_bps = 500;
    let cosmetic_advantage_denied = srv.apply_move(&cos_cmd).denial == Some(MovementDenial::CosmeticAdvantageRejected);

    let mut cap_cmd = cmd(seq + 5, "neg-cap", "player_alpha", &sess1.session_id, &sess1.token_mac, 50, 0, false, false);
    cap_cmd.claimed_inventory_slots = Some(64);
    let invalid_capacity_denied = srv.apply_move(&cap_cmd).denial == Some(MovementDenial::InvalidCapacityRejected);

    let mut m7_cmd = cmd(seq + 6, "neg-m7", "player_alpha", &sess1.session_id, &sess1.token_mac, 50, 0, false, false);
    m7_cmd.claimed_early_feature = Some("vehicle.mount".to_string());
    let early_m7_feature_denied = matches!(
        srv.apply_move(&m7_cmd).denial,
        Some(MovementDenial::DisallowedEarlyFeatureRejected(_))
    );

    let mut grant_cmd = cmd(seq + 7, "neg-grant", "player_alpha", &sess1.session_id, &sess1.token_mac, 50, 0, false, false);
    grant_cmd.claimed_inventory_grant = Some(("resource.wood".to_string(), 10));
    let speculative_inventory_grant_denied =
        srv.apply_move(&grant_cmd).denial == Some(MovementDenial::ClientPredictionCannotGrantInventory);

    assert_eq!(srv.characters["player_alpha"].canonical_sha256(), pre_neg_sha);

    // Idempotent replay of accepted move
    let r_replay = srv.apply_move(&cmd(
        1,
        "m-walk-1",
        "player_alpha",
        &sess1.session_id,
        &sess1.token_mac,
        (WALK_MM_PER_SEC * 33) / 1_000,
        0,
        false,
        false,
    ));
    let idempotent_replay_exact = r_replay.accepted && r_replay.idempotent_replay;

    // 6. Interaction & Input Accessibility Adapter (M6P-F-001-02-A)
    let mut perms = PermissionRegistry::default();
    perms.set_role("player_alpha", RoleTier::Owner);
    perms.set_role("player_beta", RoleTier::Unauthorized);

    let alpha_pos = srv.characters["player_alpha"].pos_mm;
    let (sess2, _init2) = srv
        .spawn_player(
            "player_beta",
            "sess_beta_1",
            "appearance.frontier_b",
            alpha_pos.x_mm + 500,
            alpha_pos.y_mm,
        )
        .expect("spawn beta in interaction range");
    let mut router = InteractionRouter::new("wf-f001-session-secret", perms);
    router.register_target(InteractableTarget {
        target_id: "workbench.starter.01".to_string(),
        label: "Starter Workbench".to_string(),
        pos_mm: PosMm {
            x_mm: alpha_pos.x_mm + 1_500,
            y_mm: alpha_pos.y_mm,
            z_mm: alpha_pos.z_mm,
        },
        revision: 1,
        required_capability: Capability::MachineOperate,
        interaction_count: 0,
        m6_scoped: true,
    });
    router.register_target(InteractableTarget {
        target_id: "storage.far.01".to_string(),
        label: "Distant Crate".to_string(),
        pos_mm: PosMm {
            x_mm: alpha_pos.x_mm + 8_000,
            y_mm: alpha_pos.y_mm,
            z_mm: alpha_pos.z_mm,
        },
        revision: 1,
        required_capability: Capability::InventoryView,
        interaction_count: 0,
        m6_scoped: true,
    });
    router.register_target(InteractableTarget {
        target_id: "vehicle.m7.truck".to_string(),
        label: "M7 Utility Truck".to_string(),
        pos_mm: PosMm {
            x_mm: alpha_pos.x_mm + 1_000,
            y_mm: alpha_pos.y_mm,
            z_mm: alpha_pos.z_mm,
        },
        revision: 1,
        required_capability: Capability::MachineOperate,
        interaction_count: 0,
        m6_scoped: false,
    });

    let mut profile = InputBindingProfile::default_m6();
    let keybind_conflict_blocked = matches!(
        profile.remap_primary(InputAction::Interact, "KeyW"),
        Err(RemapError::KeybindConflict { .. })
    );
    let remap_primary_accepted = profile.remap_primary(InputAction::Interact, "KeyR").is_ok();
    profile.set_activation_mode(InputAction::Sprint, ActivationMode::Toggle);
    let toggle_sprint_mode_supported =
        profile.bindings[&InputAction::Sprint].activation_mode == ActivationMode::Toggle;

    let mut visited_focus = Vec::new();
    for _ in 0..profile.focus_ring_order.len() {
        visited_focus.push(profile.cycle_focus().to_string());
    }
    let focus_ring_cycled_all = visited_focus.len() == 4;

    // Legal interaction via remapped primary key (KeyR)
    let r_int1 = router.submit_interaction(
        &srv,
        &profile,
        &InteractionIntent {
            request_id: "int-ok-1".to_string(),
            player_id: "player_alpha".to_string(),
            session_id: sess1.session_id.clone(),
            session_token: sess1.token_mac.clone(),
            key_code: "KeyR".to_string(),
            target_id: "workbench.starter.01".to_string(),
            expected_revision: 1,
        },
    );
    let legal_interaction_accepted = r_int1.accepted && r_int1.target_revision_after == 2;

    // Denials must leave world digest untouched
    let world_sha_before_denials = router.world_sha256();
    let stale_target_denied = matches!(
        router
            .submit_interaction(
                &srv,
                &profile,
                &InteractionIntent {
                    request_id: "int-stale".to_string(),
                    player_id: "player_alpha".to_string(),
                    session_id: sess1.session_id.clone(),
                    session_token: sess1.token_mac.clone(),
                    key_code: "KeyR".to_string(),
                    target_id: "workbench.starter.01".to_string(),
                    expected_revision: 1,
                },
            )
            .denial,
        Some(InteractionDenial::StaleTargetRevision { .. })
    );
    let out_of_range_denied = matches!(
        router
            .submit_interaction(
                &srv,
                &profile,
                &InteractionIntent {
                    request_id: "int-far".to_string(),
                    player_id: "player_alpha".to_string(),
                    session_id: sess1.session_id.clone(),
                    session_token: sess1.token_mac.clone(),
                    key_code: "KeyR".to_string(),
                    target_id: "storage.far.01".to_string(),
                    expected_revision: 1,
                },
            )
            .denial,
        Some(InteractionDenial::OutOfRange { .. })
    );
    let unauthorized_denied = router
        .submit_interaction(
            &srv,
            &profile,
            &InteractionIntent {
                request_id: "int-unauth".to_string(),
                player_id: "player_beta".to_string(),
                session_id: sess2.session_id.clone(),
                session_token: sess2.token_mac.clone(),
                key_code: "KeyR".to_string(),
                target_id: "workbench.starter.01".to_string(),
                expected_revision: 2,
            },
        )
        .denial
        == Some(InteractionDenial::PermissionDenied);
    let out_of_scope_target_denied = router
        .submit_interaction(
            &srv,
            &profile,
            &InteractionIntent {
                request_id: "int-m7-truck".to_string(),
                player_id: "player_alpha".to_string(),
                session_id: sess1.session_id.clone(),
                session_token: sess1.token_mac.clone(),
                key_code: "KeyR".to_string(),
                target_id: "vehicle.m7.truck".to_string(),
                expected_revision: 1,
            },
        )
        .denial
        == Some(InteractionDenial::DisallowedOutOfScopeTarget);

    // Disconnect denies action; reconnect preserves authoritative position and accepts alternate binding (KeyF)
    srv.disconnect_player("player_alpha", &sess1.session_id);
    let disconnected_denied = router
        .submit_interaction(
            &srv,
            &profile,
            &InteractionIntent {
                request_id: "int-disc".to_string(),
                player_id: "player_alpha".to_string(),
                session_id: sess1.session_id.clone(),
                session_token: sess1.token_mac.clone(),
                key_code: "KeyR".to_string(),
                target_id: "workbench.starter.01".to_string(),
                expected_revision: 2,
            },
        )
        .denial
        == Some(InteractionDenial::SessionDisconnected);
    let world_unchanged_across_all_denials = router.world_sha256() == world_sha_before_denials;

    let (sess1_re, state_re) = srv
        .reconnect_player("player_alpha", "sess_alpha_2")
        .expect("reconnect alpha");
    let reconnect_position_preserved = state_re.pos_mm == pre_neg_pos;
    let reconnect_epoch_after = state_re.reconnect_epoch;

    let r_alt = router.submit_interaction(
        &srv,
        &profile,
        &InteractionIntent {
            request_id: "int-alt-keyf".to_string(),
            player_id: "player_alpha".to_string(),
            session_id: sess1_re.session_id,
            session_token: sess1_re.token_mac,
            key_code: "KeyF".to_string(),
            target_id: "workbench.starter.01".to_string(),
            expected_revision: 2,
        },
    );
    let alternate_binding_accepted = r_alt.accepted && r_alt.target_revision_after == 3;

    let final_character_sha256 = srv.characters["player_alpha"].canonical_sha256();
    let final_interaction_world_sha256 = router.world_sha256();
    let mut dh = CanonicalHasher::new("wf-f001-scenario/1.0");
    dh.write_str(&final_character_sha256);
    dh.write_str(&final_interaction_world_sha256);
    dh.write_u64(walk_ticks_accepted);
    dh.write_u64(sprint_ticks_accepted);
    dh.write_u64(regen_ticks_completed);
    let scenario_digest_sha256 = dh.finalize_hex();

    let report = F001ScenarioReport {
        schema_version: "1.0",
        work_package: "WP-F-001",
        character_id: CHARACTER_ID,
        character_height_mm: CHARACTER_HEIGHT_MM,
        m6_active_clips: M6_ACTIVE_CLIPS.len(),
        m7_disallowed_clips: M7_DISALLOWED_CLIPS.len(),
        inventory_slots: INVENTORY_SLOTS_MAX,
        hotbar_slots: HOTBAR_SLOTS_MAX,
        interaction_range_mm: INTERACTION_RANGE_MM,
        walk_ticks_accepted,
        walk_distance_mm,
        sprint_ticks_accepted,
        sprint_min_stamina_milli: sprint_min_stamina,
        sprint_exhaustion_rejected,
        regen_ticks_completed,
        regen_final_stamina_milli,
        jump_accepted,
        air_jump_denied,
        landed_grounded,
        speed_hack_denied,
        teleport_denied,
        out_of_bounds_denied,
        veteran_bypass_denied,
        cosmetic_advantage_denied,
        invalid_capacity_denied,
        early_m7_feature_denied,
        speculative_inventory_grant_denied,
        idempotent_replay_exact,
        prediction_misprediction_snaps: pred.misprediction_snaps,
        reconnect_position_preserved,
        reconnect_epoch_after,
        keybind_conflict_blocked,
        remap_primary_accepted,
        alternate_binding_accepted,
        toggle_sprint_mode_supported,
        focus_ring_cycled_all,
        legal_interaction_accepted,
        stale_target_denied,
        out_of_range_denied,
        unauthorized_denied,
        disconnected_denied,
        out_of_scope_target_denied,
        world_unchanged_across_all_denials,
        final_character_sha256,
        final_interaction_world_sha256,
        scenario_digest_sha256,
    };

    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
