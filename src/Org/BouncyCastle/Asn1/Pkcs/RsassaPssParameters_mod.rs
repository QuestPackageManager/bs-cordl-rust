use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+RsassaPssParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "RsassaPssParameters", feature = "Org+BouncyCastle+Asn1+Pkcs+RsassaPssParameters")]
    class RsassaPssParameters: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub maskGenAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub saltLength: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub trailerField: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::RsassaPssParameters>;
            ctor fn New_0();
            ctor fn New_AlgorithmIdentifier_AlgorithmIdentifier_DerInteger_DerInteger1(hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, maskGenAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, saltLength: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, trailerField: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>);
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_AlgorithmIdentifier_AlgorithmIdentifier_DerInteger_DerInteger1(hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, maskGenAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, saltLength: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, trailerField: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>) = ".ctor";
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_HashAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_MaskGenAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_SaltLength() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_TrailerField() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
