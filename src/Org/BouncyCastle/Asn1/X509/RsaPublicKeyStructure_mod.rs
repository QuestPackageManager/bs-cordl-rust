use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+RsaPublicKeyStructure")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "RsaPublicKeyStructure", feature = "Org+BouncyCastle+Asn1+X509+RsaPublicKeyStructure")]
    class RsaPublicKeyStructure: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub modulus: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub publicExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::RsaPublicKeyStructure> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::RsaPublicKeyStructure> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_BigInteger_BigInteger0(modulus: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_BigInteger_BigInteger0(modulus: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, publicExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_Modulus() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_PublicExponent() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
