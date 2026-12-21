use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+Gost3410PrivateKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "Gost3410PrivateKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+Gost3410PrivateKeyParameters")]
    class Gost3410PrivateKeyParameters: crate::Org::BouncyCastle::Crypto::Parameters::Gost3410KeyParameters {
        fields {
            pub x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            ctor fn New_DerObjectIdentifier1(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_Gost3410Parameters0(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410Parameters>);
            inst fn _ctor_DerObjectIdentifier1(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_Gost3410Parameters0(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Gost3410Parameters>) = ".ctor";
            inst fn get_X() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
