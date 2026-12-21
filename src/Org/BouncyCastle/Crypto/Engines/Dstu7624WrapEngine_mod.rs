use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+Dstu7624WrapEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "Dstu7624WrapEngine", feature = "Org+BouncyCastle+Crypto+Engines+Dstu7624WrapEngine")]
    class Dstu7624WrapEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IWrapper,
        }
        fields {
            pub param: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>,
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Engines::Dstu7624Engine>,
            pub forWrapping: bool,
            pub blockSize: i32,
        }
        methods {
            inst fn Init(forWrapping: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(blockSizeBits: i32);
            inst fn Unwrap(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Wrap(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor(blockSizeBits: i32) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
