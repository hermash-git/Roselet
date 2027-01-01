//! Code de synchronisation (étape 42) : la clé du fichier gardé par le serveur. Tiré au hasard
//! ici, recopié par l'utilisateur sur ses autres machines, jamais envoyé au serveur.

use age::secrecy::SecretString;
use zeroize::Zeroizing;

use crate::{Result, decrypt, encrypt};

/// Base32 de Crockford : ni I, ni L, ni O, ni U, qu'on confond en recopiant.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// 128 bits de hasard.
const DATA: usize = 26;
/// Deux caractères de contrôle : une faute de frappe est signalée au lieu de passer pour un
/// mauvais code.
const LEN: usize = DATA + 2;
/// Plus grand nombre premier sous 32², pour que toute erreur sur un caractère se voie.
const CHECK: u128 = 1021;
/// Coût `scrypt` (2^14, 16 Mio) : un code de 128 bits au hasard ne se devine pas, un coût élevé
/// ne ferait que ralentir chaque synchronisation et les petites machines.
const WORK_FACTOR: u8 = 14;
/// Au-delà, le fichier n'a pas été fait par Roselet : le refuser avant de calculer.
const MAX_WORK_FACTOR: u8 = 18;

/// Vingt-huit caractères de [`ALPHABET`], sans tirets.
#[derive(Clone, PartialEq, Eq)]
pub struct SyncCode(Zeroizing<String>);

impl std::fmt::Debug for SyncCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SyncCode(***)")
    }
}

impl SyncCode {
    /// Nouveau code, tiré au hasard.
    pub fn random() -> Self {
        Self::from_bits(rand::random())
    }

    fn from_bits(bits: u128) -> Self {
        let mut text = Zeroizing::new(String::with_capacity(LEN));
        let mut push = |value: u128| text.push(char::from(ALPHABET[(value & 31) as usize]));
        for index in (0..DATA).rev() {
            push(bits >> (5 * index));
        }
        let check = bits % CHECK;
        push(check >> 5);
        push(check);
        Self(text)
    }

    /// Code saisi à la main : casse, espaces et tirets ignorés, O lu 0, I et L lus 1. `None`
    /// s'il est incomplet ou s'il contient une faute.
    pub fn parse(text: &str) -> Option<Self> {
        let (mut bits, mut check, mut len) = (0u128, 0u128, 0);
        for c in text.chars() {
            let c = match c.to_ascii_uppercase() {
                ' ' | '-' | '\u{a0}' | '\r' | '\n' | '\t' => continue,
                'O' => '0',
                'I' | 'L' => '1',
                c => c,
            };
            let value = ALPHABET.iter().position(|&a| char::from(a) == c)? as u128;
            match len {
                0 if value > 7 => return None, // 26 × 5 = 130 bits : les deux premiers sont nuls.
                0..DATA => bits = bits << 5 | value,
                DATA..LEN => check = check << 5 | value,
                _ => return None,
            }
            len += 1;
        }
        (len == LEN && check == bits % CHECK).then(|| Self::from_bits(bits))
    }

    /// Code à montrer et à recopier, par groupes de quatre caractères.
    pub fn grouped(&self) -> Zeroizing<String> {
        let mut text = Zeroizing::new(String::with_capacity(LEN + LEN / 4));
        for (index, c) in self.0.chars().enumerate() {
            if index > 0 && index % 4 == 0 {
                text.push('-');
            }
            text.push(c);
        }
        text
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    fn password(&self) -> SecretString {
        SecretString::from(self.0.as_str().to_owned())
    }

    /// Chiffre un contenu pour le serveur (format age). Rapide, contrairement à
    /// [`seal`](crate::seal) : le code n'est pas un mot de passe choisi par quelqu'un.
    pub fn seal(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        encrypt(plaintext, self.password(), Some(WORK_FACTOR))
    }

    /// Déchiffre et authentifie un contenu fait par [`seal`](Self::seal). Mauvais code =
    /// [`WrongPassword`](crate::VaultError::WrongPassword).
    pub fn open(&self, bytes: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
        decrypt(bytes, self.password(), MAX_WORK_FACTOR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VaultError;

    #[test]
    fn a_code_survives_being_copied_by_hand() {
        for bits in [0, 1, u128::MAX, 0x0123_4567_89AB_CDEF_0123_4567_89AB_CDEF] {
            let code = SyncCode::from_bits(bits);
            let shown = code.grouped();
            assert_eq!(shown.len(), 34);
            assert!(SyncCode::parse(&shown).unwrap() == code);
            let copied = format!("  {} ", shown.to_lowercase().replace('-', " "));
            assert!(SyncCode::parse(&copied).unwrap() == code);
        }
        let zero = SyncCode::from_bits(0).grouped().replace('0', "O");
        assert!(SyncCode::parse(&zero).unwrap() == SyncCode::from_bits(0));
        assert_ne!(SyncCode::random().as_str(), SyncCode::random().as_str());
        assert!(!format!("{:?}", SyncCode::random()).contains(SyncCode::random().as_str()));
    }

    /// Un caractère faux, ou deux voisins inversés : toujours vu.
    #[test]
    fn any_typing_mistake_is_seen() {
        let code = SyncCode::from_bits(0x0F1E_2D3C_4B5A_6978_8796_A5B4_C3D2_E1F0);
        let letters: Vec<char> = code.as_str().chars().collect();
        for index in 0..letters.len() {
            for &other in ALPHABET {
                let mut wrong = letters.clone();
                wrong[index] = char::from(other);
                let parsed = SyncCode::parse(&wrong.iter().collect::<String>());
                assert_eq!(parsed.is_some(), wrong == letters);
            }
            let mut swapped = letters.clone();
            swapped.swap(index, (index + 1) % letters.len());
            // Le dernier et le premier ne sont pas voisins : seul ce qui se suit compte.
            if index + 1 < letters.len() && swapped != letters {
                assert!(SyncCode::parse(&swapped.iter().collect::<String>()).is_none());
            }
        }
        let short: String = letters[1..].iter().collect();
        assert!(SyncCode::parse(&short).is_none() && SyncCode::parse("").is_none());
        let long = format!("{}0", code.as_str());
        assert!(SyncCode::parse(&long).is_none() && SyncCode::parse("U").is_none());
    }

    #[test]
    fn only_the_code_opens_the_file() {
        let code = SyncCode::random();
        let sealed = code.seal(b"contenu").unwrap();
        assert!(sealed.starts_with(b"age-encryption.org/v1\n"));
        assert_eq!(code.open(&sealed).unwrap().as_slice(), b"contenu");
        let other = SyncCode::random().open(&sealed);
        assert!(matches!(other, Err(VaultError::WrongPassword)));
        for index in [sealed.len() - 1, sealed.len() / 2] {
            let mut changed = sealed.clone();
            changed[index] ^= 1;
            assert!(code.open(&changed).is_err());
        }
        // Un fichier piégé ne fait pas calculer longtemps.
        let costly = encrypt(b"x", code.password(), Some(MAX_WORK_FACTOR + 1)).unwrap();
        let started = std::time::Instant::now();
        let refused = code.open(&costly);
        assert!(matches!(refused, Err(VaultError::TooCostly(19))));
        assert!(started.elapsed() < std::time::Duration::from_secs(1));
    }
}
