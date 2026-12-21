use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DHPublicKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DHPublicKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DHPublicKeyParameters")]
    class DHPublicKeyParameters: crate::Org::BouncyCastle::Crypto::Parameters::DHKeyParameters {
        fields {
            pub y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            inst fn Equals_DHPublicKeyParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPublicKeyParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Legendre(a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> i32;
            ctor fn New_BigInteger_DHParameters0(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>);
            ctor fn New_DerObjectIdentifier1(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, algorithmOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            static fn Validate(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, dhParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn _ctor_BigInteger_DHParameters0(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier1(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, algorithmOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            virtual(4) fn get_Y() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
