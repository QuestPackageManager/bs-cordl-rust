use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Sig+TrustSignature")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Sig", "TrustSignature", feature = "Org+BouncyCastle+Bcpg+Sig+TrustSignature")]
    class TrustSignature: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        methods {
            static fn IntToByteArray(v1: i32, v2: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_i32_1(critical: bool, depth: i32, trustAmount: i32);
            inst fn _ctor__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_i32_1(critical: bool, depth: i32, trustAmount: i32) = ".ctor";
            inst fn get_Depth() -> i32;
            inst fn get_TrustAmount() -> i32;
        }
    }
}
