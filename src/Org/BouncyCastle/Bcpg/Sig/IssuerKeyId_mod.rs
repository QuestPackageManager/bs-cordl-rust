use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Sig+IssuerKeyId")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Sig", "IssuerKeyId", feature = "Org+BouncyCastle+Bcpg+Sig+IssuerKeyId")]
    class IssuerKeyId: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        methods {
            static fn KeyIdToBytes(keyId: i64) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i64_1(critical: bool, keyId: i64);
            inst fn _ctor__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i64_1(critical: bool, keyId: i64) = ".ctor";
            inst fn get_KeyId() -> i64;
        }
    }
}
