use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpSecretKeyRing")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpSecretKeyRing", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpSecretKeyRing")]
    class PgpSecretKeyRing: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpKeyRing {
        fields {
            pub keys: __il::Gc<crate::System::Collections::IList>,
            pub extraPubKeys: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            static fn CopyWithNewPassword(ring: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRing>, oldPassPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, newPassPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, newEncAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, _cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRing>;
            inst fn Encode(outStr: __il::Gc<crate::System::IO::Stream>);
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetExtraPublicKeys() -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn GetPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>;
            inst fn GetSecretKey_0() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKey> = "GetSecretKey";
            inst fn GetSecretKey_i64_1(keyId: i64) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKey> = "GetSecretKey";
            inst fn GetSecretKeys() -> __il::Gc<crate::System::Collections::IEnumerable>;
            static fn InsertSecretKey(secRing: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRing>, secKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKey>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRing>;
            ctor fn New_IList0(keys: __il::Gc<crate::System::Collections::IList>);
            ctor fn New_IList_IList1(keys: __il::Gc<crate::System::Collections::IList>, extraPubKeys: __il::Gc<crate::System::Collections::IList>);
            ctor fn New_Il2CppArray2(encoding: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream3(inputStream: __il::Gc<crate::System::IO::Stream>);
            static fn RemoveSecretKey(secRing: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRing>, secKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKey>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRing>;
            static fn ReplacePublicKeys(secretRing: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRing>, publicRing: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKeyRing>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRing>;
            inst fn _ctor_IList0(keys: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn _ctor_IList_IList1(keys: __il::Gc<crate::System::Collections::IList>, extraPubKeys: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn _ctor_Il2CppArray2(encoding: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream3(inputStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
