use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ParametersWithSBox")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ParametersWithSBox", feature = "Org+BouncyCastle+Crypto+Parameters+ParametersWithSBox")]
    class ParametersWithSBox: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>,
            pub sBox: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetSBox() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, sBox: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, sBox: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
        }
    }
}
