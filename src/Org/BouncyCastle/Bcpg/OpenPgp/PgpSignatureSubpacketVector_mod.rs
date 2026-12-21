use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpSignatureSubpacketVector")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpSignatureSubpacketVector", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpSignatureSubpacketVector")]
    class PgpSignatureSubpacketVector: __il::Il2CppObject {
        fields {
            pub packets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>,
        }
        methods {
            inst fn GetCriticalTags() -> __il::Gc<__il::Il2CppArray<crate::Org::BouncyCastle::Bcpg::SignatureSubpacketTag>>;
            inst fn GetFeatures() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::Sig::Features>;
            inst fn GetIssuerKeyId() -> i64;
            inst fn GetKeyExpirationTime() -> i64;
            inst fn GetKeyFlags() -> i32;
            inst fn GetNotationDataOccurences() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::Sig::NotationData>>>;
            inst fn GetNotationDataOccurrences() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::Sig::NotationData>>>;
            inst fn GetPreferredCompressionAlgorithms() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn GetPreferredHashAlgorithms() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn GetPreferredSymmetricAlgorithms() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn GetSignatureCreationTime() -> crate::System::DateTime;
            inst fn GetSignatureExpirationTime() -> i64;
            inst fn GetSignerUserId() -> __il::Gc<__il::Il2CppString>;
            inst fn GetSubpacket(_cordl_type: crate::Org::BouncyCastle::Bcpg::SignatureSubpacketTag) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>;
            inst fn GetSubpackets(_cordl_type: crate::Org::BouncyCastle::Bcpg::SignatureSubpacketTag) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>;
            inst fn HasSignatureCreationTime() -> bool;
            inst fn HasSubpacket(_cordl_type: crate::Org::BouncyCastle::Bcpg::SignatureSubpacketTag) -> bool;
            inst fn IsPrimaryUserId() -> bool;
            ctor fn New(packets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>);
            inst fn ToSubpacketArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>;
            inst fn _ctor(packets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Size() -> i32;
        }
    }
}
