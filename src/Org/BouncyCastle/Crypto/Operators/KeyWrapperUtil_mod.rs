use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+KeyWrapperUtil")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "KeyWrapperUtil", feature = "Org+BouncyCastle+Crypto+Operators+KeyWrapperUtil")]
    class KeyWrapperUtil: __il::Il2CppObject {
        methods {
            ctor fn New();
            static fn UnwrapperForName(algorithm: __il::Gc<__il::Il2CppString>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IKeyUnwrapper>;
            static fn WrapperForName(algorithm: __il::Gc<__il::Il2CppString>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IKeyWrapper>;
            inst fn _ctor() = ".ctor";
        }
    }
}
