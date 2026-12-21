use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Sig+SignatureExpirationTime")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Sig", "SignatureExpirationTime", feature = "Org+BouncyCastle+Bcpg+Sig+SignatureExpirationTime")]
    class SignatureExpirationTime: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        methods {
            ctor fn New__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i64_1(critical: bool, seconds: i64);
            static fn TimeToBytes(t: i64) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i64_1(critical: bool, seconds: i64) = ".ctor";
            inst fn get_Time() -> i64;
        }
    }
}
