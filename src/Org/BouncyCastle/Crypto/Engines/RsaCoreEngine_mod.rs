use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+RsaCoreEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "RsaCoreEngine", feature = "Org+BouncyCastle+Crypto+Engines+RsaCoreEngine")]
    class RsaCoreEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IRsa,
        }
        fields {
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>,
            pub forEncryption: bool,
            pub bitSize: i32,
        }
        methods {
            inst fn CheckInitialised();
            virtual(13) fn ConvertInput(inBuf: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(14) fn ConvertOutput(result: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(11) fn GetInputBlockSize() -> i32;
            virtual(12) fn GetOutputBlockSize() -> i32;
            virtual(10) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(15) fn ProcessBlock(input: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn _ctor() = ".ctor";
        }
    }
}
