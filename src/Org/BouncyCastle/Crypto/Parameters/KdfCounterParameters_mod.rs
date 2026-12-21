use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+KdfCounterParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "KdfCounterParameters", feature = "Org+BouncyCastle+Crypto+Parameters+KdfCounterParameters")]
    class KdfCounterParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationParameters,
        }
        fields {
            pub ki: __il::Gc<__il::Il2CppArray<u8>>,
            pub fixedInputDataCounterPrefix: __il::Gc<__il::Il2CppArray<u8>>,
            pub fixedInputDataCounterSuffix: __il::Gc<__il::Il2CppArray<u8>>,
            pub r: i32,
        }
        methods {
            ctor fn New_Il2CppArray_i32_1(ki: __il::Gc<__il::Il2CppArray<u8>>, fixedInputDataCounterPrefix: __il::Gc<__il::Il2CppArray<u8>>, fixedInputDataCounterSuffix: __il::Gc<__il::Il2CppArray<u8>>, r: i32);
            ctor fn New_i32_0(ki: __il::Gc<__il::Il2CppArray<u8>>, fixedInputDataCounterSuffix: __il::Gc<__il::Il2CppArray<u8>>, r: i32);
            inst fn _ctor_Il2CppArray_i32_1(ki: __il::Gc<__il::Il2CppArray<u8>>, fixedInputDataCounterPrefix: __il::Gc<__il::Il2CppArray<u8>>, fixedInputDataCounterSuffix: __il::Gc<__il::Il2CppArray<u8>>, r: i32) = ".ctor";
            inst fn _ctor_i32_0(ki: __il::Gc<__il::Il2CppArray<u8>>, fixedInputDataCounterSuffix: __il::Gc<__il::Il2CppArray<u8>>, r: i32) = ".ctor";
            inst fn get_FixedInputData() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_FixedInputDataCounterPrefix() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_FixedInputDataCounterSuffix() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_Ki() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_R() -> i32;
        }
    }
}
