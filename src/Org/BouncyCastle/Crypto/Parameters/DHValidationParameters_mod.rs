use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DHValidationParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DHValidationParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DHValidationParameters")]
    class DHValidationParameters: __il::Il2CppObject {
        fields {
            pub seed: __il::Gc<__il::Il2CppArray<u8>>,
            pub counter: i32,
        }
        methods {
            inst fn Equals_DHValidationParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHValidationParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetSeed() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(seed: __il::Gc<__il::Il2CppArray<u8>>, counter: i32);
            inst fn _ctor(seed: __il::Gc<__il::Il2CppArray<u8>>, counter: i32) = ".ctor";
            inst fn get_Counter() -> i32;
        }
    }
}
