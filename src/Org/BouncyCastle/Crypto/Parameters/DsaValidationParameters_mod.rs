use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DsaValidationParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DsaValidationParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DsaValidationParameters")]
    class DsaValidationParameters: __il::Il2CppObject {
        fields {
            pub seed: __il::Gc<__il::Il2CppArray<u8>>,
            pub counter: i32,
            pub usageIndex: i32,
        }
        methods {
            virtual(7) fn Equals_DsaValidationParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaValidationParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(4) fn GetSeed() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray_i32_0(seed: __il::Gc<__il::Il2CppArray<u8>>, counter: i32);
            ctor fn New_i32_1(seed: __il::Gc<__il::Il2CppArray<u8>>, counter: i32, usageIndex: i32);
            inst fn _ctor_Il2CppArray_i32_0(seed: __il::Gc<__il::Il2CppArray<u8>>, counter: i32) = ".ctor";
            inst fn _ctor_i32_1(seed: __il::Gc<__il::Il2CppArray<u8>>, counter: i32, usageIndex: i32) = ".ctor";
            virtual(5) fn get_Counter() -> i32;
            virtual(6) fn get_UsageIndex() -> i32;
        }
    }
}
