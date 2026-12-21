use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+Rfc3211WrapEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "Rfc3211WrapEngine", feature = "Org+BouncyCastle+Crypto+Engines+Rfc3211WrapEngine")]
    class Rfc3211WrapEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IWrapper,
        }
        fields {
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::CbcBlockCipher>,
            pub param: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ParametersWithIV>,
            pub forWrapping: bool,
            pub _cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            virtual(8) fn Init(forWrapping: bool, param: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            virtual(11) fn Unwrap(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn Wrap(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            virtual(9) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
