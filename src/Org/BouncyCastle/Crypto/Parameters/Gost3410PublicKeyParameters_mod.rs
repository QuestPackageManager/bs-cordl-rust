use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+Gost3410PublicKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "Gost3410PublicKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+Gost3410PublicKeyParameters")]
    class Gost3410PublicKeyParameters: crate::Org::BouncyCastle::Crypto::Parameters::Gost3410KeyParameters {
        fields {
            pub y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            ctor fn New_DerObjectIdentifier1(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_Gost3410Parameters0(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410Parameters>);
            inst fn _ctor_DerObjectIdentifier1(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_Gost3410Parameters0(y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410Parameters>) = ".ctor";
            inst fn get_Y() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
