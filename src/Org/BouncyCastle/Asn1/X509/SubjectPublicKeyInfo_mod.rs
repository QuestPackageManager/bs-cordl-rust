use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+SubjectPublicKeyInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "SubjectPublicKeyInfo", feature = "Org+BouncyCastle+Asn1+X509+SubjectPublicKeyInfo")]
    class SubjectPublicKeyInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub algID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub keyData: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo> = "GetInstance";
            inst fn GetPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            ctor fn New_AlgorithmIdentifier_Asn1Encodable0(algID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, publicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_AlgorithmIdentifier_Il2CppArray1(algID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, publicKey: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            inst fn ParsePublicKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AlgorithmIdentifier_Asn1Encodable0(algID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, publicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_AlgorithmIdentifier_Il2CppArray1(algID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, publicKey: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_AlgorithmID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_PublicKeyData() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
        }
    }
}
