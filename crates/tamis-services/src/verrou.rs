//! Verrou « une action à la fois » sans attente : la seconde demande est refusée tout de suite
//! (ex. deux collectes payantes lancées par un double clic, ou par l'humain et un agent en même temps).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Verrou partagé entre les clones d'un service.
#[derive(Debug, Clone, Default)]
pub struct Verrou(Arc<AtomicBool>);

/// Jeton tenu pendant l'action ; le verrou se libère quand il est lâché (même sur erreur).
#[derive(Debug)]
pub struct Jeton(Arc<AtomicBool>);

impl Verrou {
    /// Prend le verrou s'il est libre.
    #[must_use]
    pub fn prendre(&self) -> Option<Jeton> {
        self.0
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| Jeton(self.0.clone()))
    }

    /// Vrai si une action est en cours.
    #[must_use]
    pub fn occupe(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

impl Drop for Jeton {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_refuse_puis_libere() {
        let v = Verrou::default();
        let copie = v.clone();
        let jeton = v.prendre().expect("libre");
        assert!(copie.prendre().is_none(), "le clone partage le verrou");
        assert!(v.occupe());
        drop(jeton);
        assert!(copie.prendre().is_some());
    }
}
