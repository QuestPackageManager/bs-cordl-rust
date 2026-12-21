use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DsaPrivateKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DsaPrivateKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DsaPrivateKeyParameters")]
    class DsaPrivateKeyParameters: crate::Org::BouncyCastle::Crypto::Parameters::DsaKeyParameters {
        fields {
            pub x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            inst fn Equals_DsaPrivateKeyParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaPrivateKeyParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>);
            inst fn _ctor(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>) = ".ctor";
            inst fn get_X() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
