use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DsaPublicKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DsaPublicKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DsaPublicKeyParameters")]
    class DsaPublicKeyParameters: crate::Org::BouncyCastle::Crypto::Parameters::DsaKeyParameters {
        fields {
            pub y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            inst fn Equals_DsaPublicKeyParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaPublicKeyParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>);
            static fn Validate(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn _ctor(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>) = ".ctor";
            inst fn get_Y() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
