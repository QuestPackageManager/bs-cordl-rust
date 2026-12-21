use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+RevocationKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "RevocationKey", feature = "Org+BouncyCastle+Bcpg+RevocationKey")]
    class RevocationKey: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        methods {
            static fn CreateData(signatureClass: crate::Org::BouncyCastle::Bcpg::RevocationKeyTag, keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, fingerprint: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(6) fn GetFingerprint() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_RevocationKeyTag_PublicKeyAlgorithmTag_Il2CppArray1(isCritical: bool, signatureClass: crate::Org::BouncyCastle::Bcpg::RevocationKeyTag, keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, fingerprint: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New__cordl_bool_Il2CppArray0(isCritical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_RevocationKeyTag_PublicKeyAlgorithmTag_Il2CppArray1(isCritical: bool, signatureClass: crate::Org::BouncyCastle::Bcpg::RevocationKeyTag, keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, fingerprint: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppArray0(isCritical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(5) fn get_Algorithm() -> crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag;
            virtual(4) fn get_SignatureClass() -> crate::Org::BouncyCastle::Bcpg::RevocationKeyTag;
        }
    }
}
