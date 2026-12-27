//! Préparation de la synchronisation (étape 40), sans écran : l'étape 42 appelle ces fonctions
//! hors du fil de l'interface (elles chiffrent et écrivent, donc sont lentes).

use std::path::{Path, PathBuf};

use roselet_core::{HostData, HostStore, NewIds};
use roselet_plugin::Approvals;
use roselet_vault::Vault;

use crate::{errors, t};

/// Copie `file` à côté de lui-même, datée ; `None` s'il n'existe pas.
pub(crate) fn backup(file: &Path) -> std::io::Result<Option<PathBuf>> {
    if !file.exists() {
        return Ok(None);
    }
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let stamp = jiff::ZonedDateTime::now().strftime("%Y%m%d-%H%M%S");
    let copy = file.with_file_name(format!("{name}.{stamp}.bak"));
    // `fs::copy` garde les droits (0600).
    std::fs::copy(file, &copy)?;
    Ok(Some(copy))
}

/// Ce que l'app doit reprendre après [`renumber`], à la place de ce qu'elle avait en mémoire.
pub struct Renumbered {
    pub store: HostStore,
    pub vault: Vault,
    pub approvals: Approvals,
    pub ids: NewIds,
    /// Copies des fichiers d'avant.
    pub backups: Vec<PathBuf>,
    /// La liste et les secrets sont bons, mais un ménage a échoué (accès Docker à recocher,
    /// anciens identifiants restés dans le trousseau).
    pub warnings: Vec<String>,
}

/// Donne un identifiant unique à tout ce qui date d'avant l'étape 37, dans la liste d'hôtes,
/// le trousseau et les accès Docker des plugins. `known` : liste déjà synchronisée (voir
/// [`HostStore::renumber`]).
///
/// Le trousseau doit être ouvert : c'est le seul moyen que les secrets suivent. L'ordre des
/// écritures compte : une coupure à n'importe quel moment laisse chaque hôte avec son secret, et
/// au pire des accès Docker à recocher.
pub fn renumber(
    mut store: HostStore,
    vault: &Vault,
    mut approvals: Approvals,
    known: Option<&HostData>,
) -> Result<Renumbered, String> {
    let ids = store.renumber(known);
    let after = vault.renumbered(&ids.hosts, &ids.secrets, false);
    let (mut backups, mut warnings) = (Vec::new(), Vec::new());
    if !ids.is_empty() {
        for file in [store.path(), vault.path(), approvals.path()] {
            let copy = backup(file).map_err(|e| t!("sync-backup-failed", error = e.to_string()))?;
            backups.extend(copy);
        }
        let write = |vault: &Vault| {
            let written = vault.save_job().and_then(|job| job.write());
            written.map_err(|e| errors::vault(&e))
        };
        write(&vault.renumbered(&ids.hosts, &ids.secrets, true))?;
        store.save().map_err(|e| errors::store(&e))?;
        // La liste est écrite : plus de retour en arrière, seulement des avertissements.
        if let Err(e) = approvals.renumber_docker_hosts(&ids.hosts) {
            warnings.push(t!("plugins-save-failed", error = e.to_string()));
        }
        warnings.extend(write(&after).err());
    }
    Ok(Renumbered {
        store,
        vault: after,
        approvals,
        ids,
        backups,
        warnings,
    })
}
