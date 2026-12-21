use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpSignatureSubpacketGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpSignatureSubpacketGenerator", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpSignatureSubpacketGenerator")]
    class PgpSignatureSubpacketGenerator: __il::Il2CppObject {
        fields {
            pub list: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            inst fn Generate() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignatureSubpacketVector>;
            ctor fn New();
            inst fn SetEmbeddedSignature(isCritical: bool, pgpSignature: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>);
            inst fn SetExportable(isCritical: bool, isExportable: bool);
            inst fn SetFeature(isCritical: bool, feature: u8);
            inst fn SetIssuerKeyID(isCritical: bool, keyID: i64);
            inst fn SetKeyExpirationTime(isCritical: bool, seconds: i64);
            inst fn SetKeyFlags(isCritical: bool, flags: i32);
            inst fn SetNotationData(isCritical: bool, isHumanReadable: bool, notationName: __il::Gc<__il::Il2CppString>, notationValue: __il::Gc<__il::Il2CppString>);
            inst fn SetPreferredCompressionAlgorithms(isCritical: bool, algorithms: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn SetPreferredHashAlgorithms(isCritical: bool, algorithms: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn SetPreferredSymmetricAlgorithms(isCritical: bool, algorithms: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn SetPrimaryUserId(isCritical: bool, isPrimaryUserId: bool);
            inst fn SetRevocable(isCritical: bool, isRevocable: bool);
            inst fn SetRevocationKey(isCritical: bool, keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, fingerprint: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn SetRevocationReason(isCritical: bool, reason: crate::Org::BouncyCastle::Bcpg::RevocationReasonTag, description: __il::Gc<__il::Il2CppString>);
            inst fn SetSignatureCreationTime(isCritical: bool, date: crate::System::DateTime);
            inst fn SetSignatureExpirationTime(isCritical: bool, seconds: i64);
            inst fn SetSignerUserId_Il2CppArray1(isCritical: bool, rawUserId: __il::Gc<__il::Il2CppArray<u8>>) = "SetSignerUserId";
            inst fn SetSignerUserId_Il2CppString0(isCritical: bool, userId: __il::Gc<__il::Il2CppString>) = "SetSignerUserId";
            inst fn SetTrust(isCritical: bool, depth: i32, trustAmount: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
