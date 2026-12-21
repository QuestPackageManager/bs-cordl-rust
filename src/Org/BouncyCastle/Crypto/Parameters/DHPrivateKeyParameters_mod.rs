use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DHPrivateKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DHPrivateKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DHPrivateKeyParameters")]
    class DHPrivateKeyParameters: crate::Org::BouncyCastle::Crypto::Parameters::DHKeyParameters {
        fields {
            pub x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            inst fn Equals_DHPrivateKeyParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPrivateKeyParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_BigInteger_DHParameters0(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>);
            ctor fn New_DerObjectIdentifier1(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, algorithmOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            inst fn _ctor_BigInteger_DHParameters0(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier1(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, algorithmOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn get_X() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
