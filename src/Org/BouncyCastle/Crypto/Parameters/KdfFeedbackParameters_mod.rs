use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+KdfFeedbackParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "KdfFeedbackParameters", feature = "Org+BouncyCastle+Crypto+Parameters+KdfFeedbackParameters")]
    class KdfFeedbackParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationParameters,
        }
        fields {
            pub ki: __il::Gc<__il::Il2CppArray<u8>>,
            pub iv: __il::Gc<__il::Il2CppArray<u8>>,
            pub useCounter: bool,
            pub r: i32,
            pub fixedInputData: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            static fn CreateWithCounter(ki: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>, fixedInputData: __il::Gc<__il::Il2CppArray<u8>>, r: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KdfFeedbackParameters>;
            static fn CreateWithoutCounter(ki: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>, fixedInputData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KdfFeedbackParameters>;
            ctor fn New(ki: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>, fixedInputData: __il::Gc<__il::Il2CppArray<u8>>, r: i32, useCounter: bool);
            inst fn _ctor(ki: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>, fixedInputData: __il::Gc<__il::Il2CppArray<u8>>, r: i32, useCounter: bool) = ".ctor";
            inst fn get_FixedInputData() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_Iv() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_Ki() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_R() -> i32;
            inst fn get_UseCounter() -> bool;
        }
    }
}
