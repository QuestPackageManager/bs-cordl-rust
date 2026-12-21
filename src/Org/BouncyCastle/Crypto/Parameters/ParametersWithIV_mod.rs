use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ParametersWithIV")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ParametersWithIV", feature = "Org+BouncyCastle+Crypto+Parameters+ParametersWithIV")]
    class ParametersWithIV: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>,
            pub iv: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetIV() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_ICipherParameters_Il2CppArray0(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, iv: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_i32_1(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, iv: __il::Gc<__il::Il2CppArray<u8>>, ivOff: i32, ivLen: i32);
            inst fn _ctor_ICipherParameters_Il2CppArray0(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, iv: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_i32_1(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, iv: __il::Gc<__il::Il2CppArray<u8>>, ivOff: i32, ivLen: i32) = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
        }
    }
}
