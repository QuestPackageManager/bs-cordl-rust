use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+TweakableBlockCipherParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "TweakableBlockCipherParameters", feature = "Org+BouncyCastle+Crypto+Parameters+TweakableBlockCipherParameters")]
    class TweakableBlockCipherParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub tweak: __il::Gc<__il::Il2CppArray<u8>>,
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>,
        }
        methods {
            ctor fn New(key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, tweak: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, tweak: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Key() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            inst fn get_Tweak() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
