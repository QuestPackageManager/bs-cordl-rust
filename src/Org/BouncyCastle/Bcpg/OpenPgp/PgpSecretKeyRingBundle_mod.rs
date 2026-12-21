use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpSecretKeyRingBundle")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpSecretKeyRingBundle", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpSecretKeyRingBundle")]
    class PgpSecretKeyRingBundle: __il::Il2CppObject {
        fields {
            pub secretRings: __il::Gc<crate::System::Collections::IDictionary>,
            pub order: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            static fn AddSecretKeyRing(bundle: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRingBundle>, secretKeyRing: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRing>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRingBundle>;
            inst fn Contains(keyID: i64) -> bool;
            inst fn Encode(outStr: __il::Gc<crate::System::IO::Stream>);
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetKeyRings_0() -> __il::Gc<crate::System::Collections::IEnumerable> = "GetKeyRings";
            inst fn GetKeyRings_Il2CppString1(userId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::IEnumerable> = "GetKeyRings";
            inst fn GetKeyRings_Il2CppString__cordl_bool2(userId: __il::Gc<__il::Il2CppString>, matchPartial: bool) -> __il::Gc<crate::System::Collections::IEnumerable> = "GetKeyRings";
            inst fn GetKeyRings_Il2CppString__cordl_bool__cordl_bool3(userId: __il::Gc<__il::Il2CppString>, matchPartial: bool, ignoreCase: bool) -> __il::Gc<crate::System::Collections::IEnumerable> = "GetKeyRings";
            inst fn GetSecretKey(keyId: i64) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKey>;
            inst fn GetSecretKeyRing(keyId: i64) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRing>;
            ctor fn New_IDictionary_IList0(secretRings: __il::Gc<crate::System::Collections::IDictionary>, order: __il::Gc<crate::System::Collections::IList>);
            ctor fn New_IEnumerable3(e: __il::Gc<crate::System::Collections::IEnumerable>);
            ctor fn New_Il2CppArray1(encoding: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream2(inputStream: __il::Gc<crate::System::IO::Stream>);
            static fn RemoveSecretKeyRing(bundle: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRingBundle>, secretKeyRing: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRing>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSecretKeyRingBundle>;
            inst fn _ctor_IDictionary_IList0(secretRings: __il::Gc<crate::System::Collections::IDictionary>, order: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn _ctor_IEnumerable3(e: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
            inst fn _ctor_Il2CppArray1(encoding: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream2(inputStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Size() -> i32;
        }
    }
}
