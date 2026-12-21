use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Sig+KeyFlags")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Sig", "KeyFlags", feature = "Org+BouncyCastle+Bcpg+Sig+KeyFlags")]
    class KeyFlags: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        consts {
            Authentication: i32 = 32i32;
            CertifyOther: i32 = 1i32;
            EncryptComms: i32 = 4i32;
            EncryptStorage: i32 = 8i32;
            Shared: i32 = 128i32;
            SignData: i32 = 2i32;
            Split: i32 = 16i32;
        }
        methods {
            static fn IntToByteArray(v: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_1(critical: bool, flags: i32);
            inst fn _ctor__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_1(critical: bool, flags: i32) = ".ctor";
            inst fn get_Flags() -> i32;
        }
    }
}
