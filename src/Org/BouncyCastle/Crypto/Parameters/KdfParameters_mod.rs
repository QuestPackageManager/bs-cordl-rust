use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+KdfParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "KdfParameters", feature = "Org+BouncyCastle+Crypto+Parameters+KdfParameters")]
    class KdfParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationParameters,
        }
        fields {
            pub iv: __il::Gc<__il::Il2CppArray<u8>>,
            pub shared: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetIV() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetSharedSecret() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(shared: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(shared: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
