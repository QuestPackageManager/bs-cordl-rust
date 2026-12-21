use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ParametersWithRandom")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ParametersWithRandom", feature = "Org+BouncyCastle+Crypto+Parameters+ParametersWithRandom")]
    class ParametersWithRandom: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipherParameters,
        }
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            inst fn GetRandom() -> __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>;
            ctor fn New_ICipherParameters1(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_SecureRandom0(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor_ICipherParameters1(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) = ".ctor";
            inst fn _ctor_SecureRandom0(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
            inst fn get_Random() -> __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>;
        }
    }
}
