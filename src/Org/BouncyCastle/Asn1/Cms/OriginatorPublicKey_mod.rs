use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+OriginatorPublicKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "OriginatorPublicKey", feature = "Org+BouncyCastle+Asn1+Cms+OriginatorPublicKey")]
    class OriginatorPublicKey: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub mAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub mPublicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorPublicKey> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorPublicKey> = "GetInstance";
            ctor fn New_AlgorithmIdentifier_Il2CppArray0(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, publicKey: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AlgorithmIdentifier_Il2CppArray0(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, publicKey: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_Algorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_PublicKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
        }
    }
}
