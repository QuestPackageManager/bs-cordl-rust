use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+SignatureSubpacketTag")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "SignatureSubpacketTag")]
    enum SignatureSubpacketTag: i32 {
        CreationTime = 2i32,
        EmbeddedSignature = 32i32,
        ExpireTime = 3i32,
        Exportable = 4i32,
        Features = 30i32,
        IssuerKeyId = 16i32,
        KeyExpireTime = 9i32,
        KeyFlags = 27i32,
        KeyServerPreferences = 23i32,
        NotationData = 20i32,
        Placeholder = 10i32,
        PolicyUrl = 26i32,
        PreferredCompressionAlgorithms = 22i32,
        PreferredHashAlgorithms = 21i32,
        PreferredKeyServer = 24i32,
        PreferredSymmetricAlgorithms = 11i32,
        PrimaryUserId = 25i32,
        RegExp = 6i32,
        Revocable = 7i32,
        RevocationKey = 12i32,
        RevocationReason = 29i32,
        SignatureTarget = 31i32,
        SignerUserId = 28i32,
        TrustSig = 5i32,
    }
}
