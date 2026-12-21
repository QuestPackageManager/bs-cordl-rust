use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+Rfc3394WrapEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "Rfc3394WrapEngine", feature = "Org+BouncyCastle+Crypto+Engines+Rfc3394WrapEngine")]
    class Rfc3394WrapEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IWrapper,
        }
        fields {
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub param: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>,
            pub forWrapping: bool,
            pub iv: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(8) fn Init(forWrapping: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            virtual(11) fn Unwrap(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn Wrap(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            virtual(9) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
