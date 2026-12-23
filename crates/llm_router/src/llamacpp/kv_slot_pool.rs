//! KV-cache slot pool implementing sticky `id_slot` affinity for `llama.cpp`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::error::{LlmRouterError, Result};

/// Snapshot metrics reporting slot pool occupancy and cache hit efficiency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KvSlotStats {
    pub capacity: usize,
    pub busy_slots: usize,
    pub affinity_hits: u64,
    pub evictions: u64,
}

#[derive(Debug)]
struct SlotEntry {
    in_use: bool,
    owner_session: Option<String>,
    last_used_tick: u64,
    last_prompt_tokens: u64,
}

#[derive(Debug)]
struct PoolInner {
    slots: Vec<SlotEntry>,
    session_to_slot: HashMap<String, usize>,
    tick: u64,
    affinity_hits: u64,
    evictions: u64,
}

/// Manages fixed parallel KV-cache slots (`0..capacity`) with LRU eviction.
#[derive(Debug, Clone)]
pub struct KvSlotPool {
    inner: Arc<Mutex<PoolInner>>,
}

impl KvSlotPool {
    /// Creates a new slot pool with at least one slot.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let count = capacity.max(1);
        let slots = (0..count)
            .map(|_| SlotEntry {
                in_use: false,
                owner_session: None,
                last_used_tick: 0,
                last_prompt_tokens: 0,
            })
            .collect();

        Self {
            inner: Arc::new(Mutex::new(PoolInner {
                slots,
                session_to_slot: HashMap::new(),
                tick: 0,
                affinity_hits: 0,
                evictions: 0,
            })),
        }
    }

    /// Acquires a KV-cache slot, preferring the slot previously bound to `session_key`.
    pub fn acquire(&self, session_key: &str) -> Result<KvSlotLease> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| LlmRouterError::InvalidState("KV slot pool lock poisoned".to_owned()))?;

        inner.tick = inner.tick.saturating_add(1);
        let now = inner.tick;

        // 1. Sticky affinity hit if the session's previous slot is free.
        if let Some(&idx) = inner.session_to_slot.get(session_key) {
            if let Some(slot) = inner.slots.get_mut(idx) {
                if !slot.in_use {
                    slot.in_use = true;
                    slot.last_used_tick = now;
                    inner.affinity_hits = inner.affinity_hits.saturating_add(1);
                    return Ok(KvSlotLease {
                        pool: Arc::clone(&self.inner),
                        slot_index: idx,
                    });
                }
            }
        }

        // 2. Pick an unused slot with the lowest last_used_tick (empty first, then LRU).
        let candidate = inner
            .slots
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.in_use)
            .min_by_key(|(_, s)| (s.owner_session.is_some(), s.last_used_tick))
            .map(|(idx, _)| idx);

        let Some(chosen_idx) = candidate else {
            return Err(LlmRouterError::SlotPoolExhausted {
                capacity: inner.slots.len(),
            });
        };

        if let Some(prev_owner) = inner.slots[chosen_idx].owner_session.take() {
            if prev_owner != session_key {
                inner.session_to_slot.remove(&prev_owner);
                inner.evictions = inner.evictions.saturating_add(1);
            }
        }

        inner.slots[chosen_idx].in_use = true;
        inner.slots[chosen_idx].owner_session = Some(session_key.to_owned());
        inner.slots[chosen_idx].last_used_tick = now;
        inner.session_to_slot.insert(session_key.to_owned(), chosen_idx);

        Ok(KvSlotLease {
            pool: Arc::clone(&self.inner),
            slot_index: chosen_idx,
        })
    }

    /// Returns a point-in-time snapshot of occupancy and cache-hit statistics.
    pub fn stats(&self) -> Result<KvSlotStats> {
        let inner = self
            .inner
            .lock()
            .map_err(|_| LlmRouterError::InvalidState("KV slot pool lock poisoned".to_owned()))?;
        let busy_slots = inner.slots.iter().filter(|s| s.in_use).count();
        Ok(KvSlotStats {
            capacity: inner.slots.len(),
            busy_slots,
            affinity_hits: inner.affinity_hits,
            evictions: inner.evictions,
        })
    }
}

/// RAII lease releasing a `llama.cpp` KV-cache slot automatically on drop.
#[derive(Debug)]
pub struct KvSlotLease {
    pool: Arc<Mutex<PoolInner>>,
    slot_index: usize,
}

impl KvSlotLease {
    /// Numeric `id_slot` value passed to `llama-server`.
    #[must_use]
    pub fn slot_id(&self) -> u32 {
        self.slot_index as u32
    }

    /// Records the prompt token count retained in this slot after completion.
    pub fn mark_prompt_hash(&self, prompt_tokens: u64) {
        if let Ok(mut inner) = self.pool.lock() {
            if let Some(slot) = inner.slots.get_mut(self.slot_index) {
                slot.last_prompt_tokens = prompt_tokens;
            }
        }
    }
}

impl Drop for KvSlotLease {
    fn drop(&mut self) {
        if let Ok(mut inner) = self.pool.lock() {
            if let Some(slot) = inner.slots.get_mut(self.slot_index) {
                slot.in_use = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sticky_affinity_reuses_same_slot() -> Result<()> {
        let pool = KvSlotPool::new(2);
        let first_id = {
            let lease = pool.acquire("agent-architect")?;
            lease.slot_id()
        };
        let second_id = {
            let lease = pool.acquire("agent-architect")?;
            lease.slot_id()
        };
        assert_eq!(first_id, second_id);
        assert_eq!(pool.stats()?.affinity_hits, 1);
        Ok(())
    }

    #[test]
    fn reports_exhausted_when_all_slots_busy() -> Result<()> {
        let pool = KvSlotPool::new(1);
        let _active = pool.acquire("session-a")?;
        assert!(matches!(
            pool.acquire("session-b"),
            Err(LlmRouterError::SlotPoolExhausted { capacity: 1 })
        ));
        Ok(())
    }
}
