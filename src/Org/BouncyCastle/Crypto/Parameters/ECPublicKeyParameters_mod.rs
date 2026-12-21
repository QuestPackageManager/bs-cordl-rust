use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+ECPublicKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "ECPublicKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+ECPublicKeyParameters")]
    class ECPublicKeyParameters: crate::Org::BouncyCastle::Crypto::Parameters::ECKeyParameters {
        fields {
            pub q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
        }
        methods {
            inst fn Equals_ECPublicKeyParameters1(other: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_ECPoint_DerObjectIdentifier1(q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_ECPoint_ECDomainParameters0(q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>);
            ctor fn New_Il2CppString_ECPoint_DerObjectIdentifier3(algorithm: __il::Gc<__il::Il2CppString>, q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_Il2CppString_ECPoint_ECDomainParameters2(algorithm: __il::Gc<__il::Il2CppString>, q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>);
            inst fn _ctor_ECPoint_DerObjectIdentifier1(q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_ECPoint_ECDomainParameters0(q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>) = ".ctor";
            inst fn _ctor_Il2CppString_ECPoint_DerObjectIdentifier3(algorithm: __il::Gc<__il::Il2CppString>, q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, publicKeyParamSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_Il2CppString_ECPoint_ECDomainParameters2(algorithm: __il::Gc<__il::Il2CppString>, q: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>) = ".ctor";
            inst fn get_Q() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
        }
    }
}
