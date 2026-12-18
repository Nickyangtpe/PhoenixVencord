//! Minimal ASN.1 DER encoder and ECDSA P-256 self-signed CA + leaf cert
//! generator for local MITM fallback testing.
//!
//! Uses `ring` (already in the offline cache) so no external CA crate is needed.
//! Generated CAs carry an X.509 NameConstraints extension restricting leaf
//! certificates to Discord domains (`discord.com`, `discordapp.com`,
//! `discord.gg`, `discord.media`, `discordapp.net`) so a trusted local CA
//! cannot sign for arbitrary websites.

use ring::rand::SystemRandom;
use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_ASN1_SIGNING};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const DISCORD_PERMITTED_DOMAINS: &[&str] = &[
    ".discord.com",
    "discord.com",
    ".discordapp.com",
    "discordapp.com",
    ".discord.gg",
    "discord.gg",
    ".discord.media",
    "discord.media",
    ".discordapp.net",
    "discordapp.net",
];

#[derive(Debug)]
pub struct CaAuthority {
    ca_der: CertificateDer<'static>,
    ca_pkcs8: Vec<u8>,
    rng: SystemRandom,
    cache: Mutex<HashMap<String, Arc<rustls::sign::CertifiedKey>>>,
}

impl CaAuthority {
    pub fn generate_ephemeral() -> Result<Self, String> {
        let rng = SystemRandom::new();
        let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &rng)
            .map_err(|_| "failed to generate CA keypair")?;
        let key = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, pkcs8.as_ref(), &rng)
            .map_err(|_| "failed to parse CA pkcs8")?;

        let ca_der = build_ca_cert(&key, &rng)?;
        Ok(Self {
            ca_der: CertificateDer::from(ca_der),
            ca_pkcs8: pkcs8.as_ref().to_vec(),
            rng,
            cache: Mutex::new(HashMap::new()),
        })
    }

    #[allow(dead_code)]
    pub fn ca_der(&self) -> &[u8] {
        self.ca_der.as_ref()
    }

    pub fn ca_pem(&self) -> String {
        pem_encode("CERTIFICATE", self.ca_der.as_ref())
    }

    pub fn cert_for_host(&self, host: &str) -> Result<Arc<rustls::sign::CertifiedKey>, String> {
        let host_clean = host.split(':').next().unwrap_or(host).to_ascii_lowercase();
        {
            let guard = self.cache.lock().map_err(|_| "cache lock poisoned")?;
            if let Some(existing) = guard.get(&host_clean) {
                return Ok(Arc::clone(existing));
            }
        }

        let ca_key = EcdsaKeyPair::from_pkcs8(
            &ECDSA_P256_SHA256_ASN1_SIGNING,
            &self.ca_pkcs8,
            &self.rng,
        )
        .map_err(|_| "failed to reload CA key")?;

        let leaf_pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &self.rng)
            .map_err(|_| "failed to generate leaf keypair")?;
        let leaf_key = EcdsaKeyPair::from_pkcs8(
            &ECDSA_P256_SHA256_ASN1_SIGNING,
            leaf_pkcs8.as_ref(),
            &self.rng,
        )
        .map_err(|_| "failed to parse leaf keypair")?;

        let leaf_der = build_leaf_cert(&host_clean, &leaf_key, &ca_key, &self.rng)?;
        let signing_key = rustls::crypto::ring::sign::any_ecdsa_type(&PrivateKeyDer::Pkcs8(
            PrivatePkcs8KeyDer::from(leaf_pkcs8.as_ref().to_vec()),
        ))
        .map_err(|e| format!("rustls signing key error: {e}"))?;

        let ck = Arc::new(rustls::sign::CertifiedKey::new(
            vec![CertificateDer::from(leaf_der), self.ca_der.clone()],
            signing_key,
        ));

        let mut guard = self.cache.lock().map_err(|_| "cache lock poisoned")?;
        guard.insert(host_clean, Arc::clone(&ck));
        Ok(ck)
    }
}

fn pem_encode(label: &str, der: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut b64 = String::with_capacity((der.len() + 2) / 3 * 4);
    for chunk in der.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        b64.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        b64.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        b64.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        b64.push(if chunk.len() > 2 {
            TABLE[(n & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    let mut out = format!("-----BEGIN {label}-----\n");
    for line in b64.as_bytes().chunks(64) {
        out.push_str(std::str::from_utf8(line).unwrap());
        out.push('\n');
    }
    out.push_str(&format!("-----END {label}-----\n"));
    out
}

// --- Minimal DER helpers ---

fn tlv(tag: u8, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + body.len());
    out.push(tag);
    if body.len() < 128 {
        out.push(body.len() as u8);
    } else {
        let mut len_bytes = Vec::new();
        let mut n = body.len();
        while n > 0 {
            len_bytes.push((n & 0xff) as u8);
            n >>= 8;
        }
        len_bytes.reverse();
        out.push(0x80 | (len_bytes.len() as u8));
        out.extend_from_slice(&len_bytes);
    }
    out.extend_from_slice(body);
    out
}

fn seq(parts: &[&[u8]]) -> Vec<u8> {
    let mut inner = Vec::new();
    for p in parts {
        inner.extend_from_slice(p);
    }
    tlv(0x30, &inner)
}

fn set(parts: &[&[u8]]) -> Vec<u8> {
    let mut inner = Vec::new();
    for p in parts {
        inner.extend_from_slice(p);
    }
    tlv(0x31, &inner)
}

fn int_bytes(bytes: &[u8]) -> Vec<u8> {
    let trimmed = bytes
        .iter()
        .position(|&b| b != 0)
        .map_or(&bytes[bytes.len() - 1..], |i| &bytes[i..]);
    let mut v = Vec::with_capacity(trimmed.len() + 1);
    if trimmed[0] & 0x80 != 0 {
        v.push(0);
    }
    v.extend_from_slice(trimmed);
    tlv(0x02, &v)
}

fn bit_string(bytes: &[u8]) -> Vec<u8> {
    let mut inner = Vec::with_capacity(1 + bytes.len());
    inner.push(0);
    inner.extend_from_slice(bytes);
    tlv(0x03, &inner)
}

fn oid(bytes: &[u8]) -> Vec<u8> {
    tlv(0x06, bytes)
}

// OID 1.2.840.10045.4.3.2 (ecdsa-with-SHA256)
const OID_ECDSA_SHA256: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x04, 0x03, 0x02];
// OID 1.2.840.10045.2.1 (ecPublicKey)
const OID_EC_PUBLIC_KEY: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01];
// OID 1.2.840.10045.3.1.7 (prime256v1 / P-256)
const OID_PRIME256V1: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07];
// OID 2.5.4.3 (commonName)
const OID_CN: &[u8] = &[0x55, 0x04, 0x03];
// OID 2.5.29.19 (basicConstraints)
const OID_BASIC_CONSTRAINTS: &[u8] = &[0x55, 0x1D, 0x13];
// OID 2.5.29.15 (keyUsage)
const OID_KEY_USAGE: &[u8] = &[0x55, 0x1D, 0x0F];
// OID 2.5.29.17 (subjectAltName)
const OID_SAN: &[u8] = &[0x55, 0x1D, 0x11];
// OID 2.5.29.30 (nameConstraints)
const OID_NAME_CONSTRAINTS: &[u8] = &[0x55, 0x1D, 0x1E];
// OID 1.3.6.1.5.5.7.3.1 (id-kp-serverAuth)
const OID_SERVER_AUTH: &[u8] = &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x01];
// OID 2.5.29.37 (extKeyUsage)
const OID_EKU: &[u8] = &[0x55, 0x1D, 0x25];

fn name_cn(cn: &str) -> Vec<u8> {
    let atv = seq(&[&oid(OID_CN), &tlv(0x0C, cn.as_bytes())]);
    let rdn = set(&[&atv]);
    seq(&[&rdn])
}

fn validity_2025_to_2035() -> Vec<u8> {
    let not_before = tlv(0x17, b"250101000000Z");
    let not_after = tlv(0x17, b"350101000000Z");
    seq(&[&not_before, &not_after])
}

fn spki_p256(pub_bytes: &[u8]) -> Vec<u8> {
    let alg = seq(&[&oid(OID_EC_PUBLIC_KEY), &oid(OID_PRIME256V1)]);
    seq(&[&alg, &bit_string(pub_bytes)])
}

fn extension(ext_oid: &[u8], critical: bool, value: &[u8]) -> Vec<u8> {
    let oct = tlv(0x04, value);
    if critical {
        seq(&[&oid(ext_oid), &tlv(0x01, &[0xFF]), &oct])
    } else {
        seq(&[&oid(ext_oid), &oct])
    }
}

fn sign_tbs(tbs: &[u8], signer: &EcdsaKeyPair, rng: &SystemRandom) -> Result<Vec<u8>, String> {
    let sig = signer
        .sign(rng, tbs)
        .map_err(|_| "ECDSA signing failed")?;
    let sig_alg = seq(&[&oid(OID_ECDSA_SHA256)]);
    Ok(seq(&[tbs, &sig_alg, &bit_string(sig.as_ref())]))
}

fn build_ca_cert(ca_key: &EcdsaKeyPair, rng: &SystemRandom) -> Result<Vec<u8>, String> {
    let version = tlv(0xA0, &int_bytes(&[2])); // v3
    let serial = int_bytes(&[0x01]);
    let sig_alg = seq(&[&oid(OID_ECDSA_SHA256)]);
    let issuer = name_cn("PhoenixVencord Local CA");
    let validity = validity_2025_to_2035();
    let spki = spki_p256(ca_key.public_key().as_ref());

    let bc = extension(OID_BASIC_CONSTRAINTS, true, &seq(&[&tlv(0x01, &[0xFF])]));
    // keyUsage: keyCertSign (bit 5) + cRLSign (bit 6) => 0x06 in big-endian bitstring with 1 unused bit?
    // Standard keyCertSign(5), cRLSign(6): byte 0x06 with 1 unused bit (0x01 0x06) or 0x06 unused=0 (bits 5,6 = 0x04|0x02 = 0x06).
    let ku = extension(OID_KEY_USAGE, true, &tlv(0x03, &[0x01, 0x06]));

    let mut subtrees = Vec::new();
    for d in DISCORD_PERMITTED_DOMAINS {
        let general_name = tlv(0x82, d.as_bytes()); // dNSName [2]
        subtrees.extend_from_slice(&seq(&[&general_name]));
    }
    let nc_body = seq(&[&tlv(0xA0, &subtrees)]); // permittedSubtrees [0]
    let nc = extension(OID_NAME_CONSTRAINTS, true, &nc_body);

    let exts = tlv(0xA3, &seq(&[&bc, &ku, &nc]));
    let tbs = seq(&[
        &version,
        &serial,
        &sig_alg,
        &issuer,
        &validity,
        &issuer,
        &spki,
        &exts,
    ]);
    sign_tbs(&tbs, ca_key, rng)
}

fn build_leaf_cert(
    host: &str,
    leaf_key: &EcdsaKeyPair,
    ca_key: &EcdsaKeyPair,
    rng: &SystemRandom,
) -> Result<Vec<u8>, String> {
    let version = tlv(0xA0, &int_bytes(&[2]));
    let mut serial_bytes = [0u8; 8];
    ring::rand::SecureRandom::fill(rng, &mut serial_bytes).map_err(|_| "rng failed")?;
    serial_bytes[0] &= 0x7F;
    if serial_bytes == [0u8; 8] {
        serial_bytes[7] = 1;
    }
    let serial = int_bytes(&serial_bytes);
    let sig_alg = seq(&[&oid(OID_ECDSA_SHA256)]);
    let issuer = name_cn("PhoenixVencord Local CA");
    let subject = name_cn(host);
    let validity = validity_2025_to_2035();
    let spki = spki_p256(leaf_key.public_key().as_ref());

    let bc = extension(OID_BASIC_CONSTRAINTS, false, &seq(&[]));
    let san = extension(OID_SAN, false, &seq(&[&tlv(0x82, host.as_bytes())]));
    let eku = extension(OID_EKU, false, &seq(&[&oid(OID_SERVER_AUTH)]));
    let exts = tlv(0xA3, &seq(&[&bc, &san, &eku]));

    let tbs = seq(&[
        &version,
        &serial,
        &sig_alg,
        &issuer,
        &validity,
        &subject,
        &spki,
        &exts,
    ]);
    sign_tbs(&tbs, ca_key, rng)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_ca_and_leaf_certificate() {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let ca = CaAuthority::generate_ephemeral().unwrap();
        assert!(ca.ca_pem().contains("BEGIN CERTIFICATE"));
        let leaf = ca.cert_for_host("discord.com").unwrap();
        assert_eq!(leaf.cert.len(), 2);
    }
}
