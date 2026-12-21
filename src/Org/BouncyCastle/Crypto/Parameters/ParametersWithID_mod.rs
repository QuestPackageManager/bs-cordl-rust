use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ParametersWithID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ParametersWithID", feature = "Org+BouncyCastle+Crypto+Parameters+ParametersWithID")]
    class ParametersWithID: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>,
            pub id: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetID() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_ICipherParameters_Il2CppArray0(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, id: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_i32_1(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, id: __il::Gc<__il::Il2CppArray<u8>>, idOff: i32, idLen: i32);
            inst fn _ctor_ICipherParameters_Il2CppArray0(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, id: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_i32_1(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, id: __il::Gc<__il::Il2CppArray<u8>>, idOff: i32, idLen: i32) = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
        }
    }
}
