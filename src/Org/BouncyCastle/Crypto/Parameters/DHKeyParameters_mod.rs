use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DHKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DHKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DHKeyParameters")]
    class DHKeyParameters: crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter {
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>,
            pub algorithmOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
        }
        methods {
            inst fn Equals_DHKeyParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHKeyParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_DerObjectIdentifier1(isPrivate: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, algorithmOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New__cordl_bool_DHParameters0(isPrivate: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>);
            inst fn _ctor_DerObjectIdentifier1(isPrivate: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, algorithmOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor__cordl_bool_DHParameters0(isPrivate: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) = ".ctor";
            inst fn get_AlgorithmOid() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>;
        }
    }
}
