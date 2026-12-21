use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+IesParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "IesParameters", feature = "Org+BouncyCastle+Crypto+Parameters+IesParameters")]
    class IesParameters: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub derivation: __il::Gc<__il::Il2CppArray<u8>>,
            pub encoding: __il::Gc<__il::Il2CppArray<u8>>,
            pub macKeySize: i32,
        }
        methods {
            inst fn GetDerivationV() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetEncodingV() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(derivation: __il::Gc<__il::Il2CppArray<u8>>, encoding: __il::Gc<__il::Il2CppArray<u8>>, macKeySize: i32);
            inst fn _ctor(derivation: __il::Gc<__il::Il2CppArray<u8>>, encoding: __il::Gc<__il::Il2CppArray<u8>>, macKeySize: i32) = ".ctor";
            inst fn get_MacKeySize() -> i32;
        }
    }
}
