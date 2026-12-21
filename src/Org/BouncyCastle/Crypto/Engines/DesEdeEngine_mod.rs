use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+DesEdeEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "DesEdeEngine", feature = "Org+BouncyCastle+Crypto+Engines+DesEdeEngine")]
    class DesEdeEngine: crate::Org::BouncyCastle::Crypto::Engines::DesEngine {
        fields {
            pub workingKey1: __il::Gc<__il::Il2CppArray<i32>>,
            pub workingKey2: __il::Gc<__il::Il2CppArray<i32>>,
            pub workingKey3: __il::Gc<__il::Il2CppArray<i32>>,
            pub forEncryption: bool,
        }
        methods {
            virtual(14) fn GetBlockSize() -> i32;
            virtual(11) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(15) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(16) fn Reset();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
