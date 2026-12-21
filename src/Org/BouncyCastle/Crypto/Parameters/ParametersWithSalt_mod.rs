use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ParametersWithSalt")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ParametersWithSalt", feature = "Org+BouncyCastle+Crypto+Parameters+ParametersWithSalt")]
    class ParametersWithSalt: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub salt: __il::Gc<__il::Il2CppArray<u8>>,
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>,
        }
        methods {
            inst fn GetSalt() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_ICipherParameters_Il2CppArray0(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, salt: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_i32_1(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, salt: __il::Gc<__il::Il2CppArray<u8>>, saltOff: i32, saltLen: i32);
            inst fn _ctor_ICipherParameters_Il2CppArray0(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, salt: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_i32_1(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, salt: __il::Gc<__il::Il2CppArray<u8>>, saltOff: i32, saltLen: i32) = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
        }
    }
}
