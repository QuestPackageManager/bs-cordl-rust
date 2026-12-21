use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DesEdeParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DesEdeParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DesEdeParameters")]
    class DesEdeParameters: crate::Org::BouncyCastle::Crypto::Parameters::DesParameters {
        consts {
            DesEdeKeyLength: i32 = 24i32;
        }
        methods {
            static fn FixKey(key: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, keyLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn IsReal2Key(key: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> bool;
            static fn IsReal3Key(key: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> bool;
            static fn IsRealEdeKey(key: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> bool;
            static fn IsWeakKey_Il2CppArray2(key: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "IsWeakKey";
            static fn IsWeakKey_i32_1(key: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> bool = "IsWeakKey";
            static fn IsWeakKey_i32_i32_0(key: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> bool = "IsWeakKey";
            ctor fn New_Il2CppArray0(key: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_i32_1(key: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, keyLen: i32);
            inst fn _ctor_Il2CppArray0(key: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_i32_1(key: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, keyLen: i32) = ".ctor";
        }
    }
}
