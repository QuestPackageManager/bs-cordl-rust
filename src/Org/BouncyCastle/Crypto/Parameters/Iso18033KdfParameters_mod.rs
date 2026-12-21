use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+Iso18033KdfParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "Iso18033KdfParameters", feature = "Org+BouncyCastle+Crypto+Parameters+Iso18033KdfParameters")]
    class Iso18033KdfParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationParameters,
        }
        fields {
            pub seed: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetSeed() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(seed: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(seed: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
