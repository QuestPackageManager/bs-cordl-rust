use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+Signature")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "Signature", feature = "Org+BouncyCastle+Asn1+Ocsp+Signature")]
    class Signature: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub signatureAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub signatureValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
            pub certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::Signature> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::Signature> = "GetInstance";
            inst fn GetSignatureOctets() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_AlgorithmIdentifier_DerBitString0(signatureAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signatureValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            ctor fn New_AlgorithmIdentifier_DerBitString_Asn1Sequence1(signatureAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signatureValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AlgorithmIdentifier_DerBitString0(signatureAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signatureValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = ".ctor";
            inst fn _ctor_AlgorithmIdentifier_DerBitString_Asn1Sequence1(signatureAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signatureValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_Certs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
            inst fn get_SignatureAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_SignatureValue() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
        }
    }
}
