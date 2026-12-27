// SPDX-License-Identifier: GPL-3.0-or-later
//! À qui répond une réponse. Un travail lent garde le jeton de la page qui l'a demandé. Si la page est partie ou
//! demande autre chose, son jeton a changé et la réponse se perd.
use std::sync::atomic::{AtomicU64, Ordering};

static SUIVANT: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Jeton(u64);

/// Jamais deux fois le même.
impl Default for Jeton {
    fn default() -> Self {
        Self(SUIVANT.fetch_add(1, Ordering::Relaxed))
    }
}

impl Jeton {
    /// Une demande de plus : les réponses d'avant ne valent plus.
    pub(crate) fn changer(&mut self) -> Self {
        *self = Self::default();
        *self
    }
}
