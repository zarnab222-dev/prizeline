use super::*;
use prizeline_core::PromptKind;
use prizeline_env::*;

fn array(id: u8) -> Result<ArrayId> {
    ArrayId::from_u8(id).ok_or(invalid("unknown array id"))
}
pub(crate) fn flag(v: u8) -> Result<bool> {
    match v {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(invalid("invalid flag")),
    }
}

#[cfg(test)]
pub(crate) fn schema(
    g: &mut Guard<'_>,
    ptr: *const PrizelineSchemaDescriptorC,
) -> Result<SchemaDescriptor> {
    schema_with_scales(g, ptr, std::ptr::null(), 0)
}

pub(crate) fn schema_with_scales(
    g: &mut Guard<'_>,
    ptr: *const PrizelineSchemaDescriptorC,
    scales_ptr: *const f32,
    n_scales: u32,
) -> Result<SchemaDescriptor> {
    let c = g.one(ptr)?;
    let mut s = SchemaDescriptor::reference_v4();
    let [
        deck,
        hand,
        discard,
        prizes,
        stadium,
        attached,
        looking,
        active,
        bench,
    ] = c.zone_codes;
    s.zone_codes = ZoneCodes {
        deck,
        hand,
        discard,
        prizes,
        stadium,
        attached,
        looking,
        active,
        bench,
    };
    let [
        deck,
        hand,
        trash,
        active,
        bench,
        prize,
        stadium,
        energy,
        tool,
        pre_evo,
        _,
        looking,
    ] = c.area_codes;
    s.area_codes = AreaCodes {
        deck,
        hand,
        trash,
        active,
        bench,
        prize,
        stadium,
        energy,
        tool,
        pre_evo,
        looking,
    };
    let [
        readout,
        prize_race,
        turn_state,
        selection,
        opponent_summary,
        player_state,
        turn_history,
        resolution,
    ] = c.f5_tokens;
    s.f5_tokens = F5Tokens {
        readout,
        prize_race,
        turn_state,
        selection,
        opponent_summary,
        player_state,
        turn_history,
        resolution,
    };
    let [
        number,
        yes,
        no,
        card,
        tool_card,
        energy_card,
        energy,
        play,
        attach,
        evolve,
        ability,
        discard,
        retreat,
        attack,
        end,
        skill,
        special_condition,
        submit,
    ] = c.f4_types;
    s.f4_types = F4Types {
        number,
        yes,
        no,
        card,
        tool_card,
        energy_card,
        energy,
        play,
        attach,
        evolve,
        ability,
        discard,
        retreat,
        attack,
        end,
        skill,
        special_condition,
        submit,
    };
    let [
        s0,
        s1,
        switch,
        promotion,
        attach_target,
        attach_card,
        d0,
        d1,
    ] = c.selection_contexts;
    s.selection_contexts = SelectionContexts {
        setup: (s0, s1),
        switch,
        promotion,
        attach_target,
        attach_card,
        damage_counter: (d0, d1),
        recon_context: c.recon_context,
    };
    for (kind, context) in [
        (PromptKind::SetupActive, s0),
        (PromptKind::SetupBench, s1),
        (PromptKind::ChooseOwnBenchSwitch, switch),
        (PromptKind::ChooseOpponentBenchSwitch, switch),
        (PromptKind::PromoteBenched, promotion),
        (PromptKind::ChooseTopDeckKeep, c.recon_context),
        (PromptKind::ChooseBenchCounterTarget, d0),
        (PromptKind::VmChooseSlot, attach_target),
        (PromptKind::VmChooseCardDef, attach_card),
    ] {
        s.prompt_codes[kind as usize].context = context;
    }
    s.retreat_bench_prompt.context = switch;
    s.text_prompt_types = c.text_prompt_types;
    s.overrides = OverrideExtIds {
        recon_directive_ext_id: c.recon_directive_ext_id,
        energy_fetch_attach_ext_id: c.energy_fetch_attach_ext_id,
        card_only_reparent_ext_id: c.card_only_reparent_ext_id,
    };
    for (dst, src) in s.token_family_order.iter_mut().zip(c.token_family_order) {
        *dst = *Family::ALL
            .get(src as usize)
            .ok_or(invalid("unknown family"))?;
    }
    s.f4_eligible_col = u16::try_from(c.f4_eligible_col)
        .ok()
        .filter(|&i| i < ArrayId::F4Int8.reference_width())
        .ok_or(invalid("eligible column out of range"))?;
    let raw_slots = g.read(c.field_slots_ptr, c.field_slots_len as usize)?;
    let scales: Option<&[f32]> = if n_scales == 0 {
        None
    } else if n_scales != c.field_slots_len {
        return Err(invalid("field scale count disagrees with field_slots_len"));
    } else {
        Some(g.read(scales_ptr, n_scales as usize)?)
    };
    s.field_slots = raw_slots
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let scale = scales.map_or(1.0, |v| v[i]);
            Ok(FieldSlotSpec {
                semantic_field: SemanticField::from_u16(f.semantic_field)
                    .ok_or(invalid("unknown semantic field"))?,
                array_id: array(f.array_id)?,
                col_idx: f.col_idx,
                valid_col_idx: f.valid_col_idx,
                scale,
            })
        })
        .collect::<Result<_>>()?;
    s.static_zero_groups = g
        .read(c.static_zero_groups_ptr, c.static_zero_groups_len as usize)?
        .iter()
        .map(|z| {
            if !matches!(z.mask_flag, 1 | 2 | 4 | 8 | 16) {
                return Err(invalid("unknown mask flag"));
            }
            Ok(StaticZeroGroup {
                mask_flag: z.mask_flag,
                array_id: array(z.array_id)?,
                token_filter: z.token_filter,
                col_indices: g.read(z.cols_ptr, z.cols_len as usize)?.to_vec(),
            })
        })
        .collect::<Result<_>>()?;
    s.validate()?;
    Ok(s)
}

pub(crate) fn vocab(
    g: &mut Guard<'_>,
    p: *const PrizelineVocabMapC,
    count: usize,
) -> Result<VocabRemap> {
    let v = g.one(p)?;
    if v.n_defs as usize != count || v.n_card_meta != v.n_defs {
        return Err(invalid("vocabulary size"));
    }
    let keys = g.read(v.attack_by_ext_keys_ptr, v.n_ext_attacks as usize)?;
    let vals = g.read(v.attack_by_ext_vals_ptr.cast::<[i32; 2]>(), keys.len())?;
    let card_meta = g
        .read(v.card_meta_ptr, count)?
        .iter()
        .map(|m| {
            Ok(CardObsMeta {
                supertype: m.supertype,
                stage: m.stage,
                element: m.element,
                max_hp: m.max_hp,
                base_retreat: m.base_retreat,
                prize_value: m.prize_value,
                rule_box: flag(m.rule_box)?,
                tera: flag(m.tera)?,
                ace_spec: flag(m.ace_spec)?,
                energy_provides: m.energy_provides,
                energy_amount: m.energy_amount,
                trainer_kind: m.trainer_kind,
            })
        })
        .collect::<Result<_>>()?;
    VocabRemap {
        card_def_to_ext: g.read(v.card_def_to_ext_ptr, count)?.to_vec(),
        attack_by_ext: keys.iter().copied().zip(vals.iter().copied()).collect(),
        card_meta,
    }
    .validated(count)
}

pub(crate) fn config(c: PrizelinePoolConfigC) -> Result<PoolConfig> {
    let mut cfg = PoolConfig::new(c.n_slots as usize, c.n_workers as usize);
    if !matches!(c.n_groups, 1 | 2) || c.n_slots < c.n_groups || c.n_workers == 0 {
        return Err(invalid("invalid pool dimensions"));
    }
    cfg.n_groups = c.n_groups as u8;
    cfg.ctde_priv = flag(c.ctde_priv)?;
    flag(c.tight_seq_len)?;
    if !(0.0..=1.0).contains(&c.unknown_opponent_rate) {
        return Err(invalid("invalid mask probability"));
    }
    cfg.adapter = match c.action_adapter {
        0 => ActionAdapter::NativeDirect,
        1 => ActionAdapter::DittoCompat,
        _ => return Err(invalid("unknown action adapter")),
    };
    cfg.obs_mode = match c.obs_mode {
        0 => ObsMode::NativePlayerView,
        1 => ObsMode::ServedLiveMasked(LiveMaskConfig {
            mask_flags: (c.mask_flags & 31) as u8,
            snapshot_belief: c.mask_flags & 16 != 0,
            selection_context: c.mask_flags & 256 != 0,
            damage_budget: c.mask_flags & 512 != 0,
            unknown_opponent_rate: (
                (f64::from(c.unknown_opponent_rate) * f64::from(1u32 << 31)).round() as u32,
                1 << 31,
            ),
            ..LiveMaskConfig::default()
        }),
        _ => return Err(invalid("unknown observation mode")),
    };
    Ok(cfg)
}
