use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+PrivateKeyInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "PrivateKeyInfo", feature = "Org+BouncyCastle+Asn1+Pkcs+PrivateKeyInfo")]
    class PrivateKeyInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub privateKeyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub privateKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub publicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo> = "GetInstance";
            static fn GetVersionValue(version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>) -> i32;
            ctor fn New_AlgorithmIdentifier_Asn1Encodable0(privateKeyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, privateKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_AlgorithmIdentifier_Asn1Encodable_Asn1Set1(privateKeyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, privateKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            ctor fn New_AlgorithmIdentifier_Asn1Encodable_Asn1Set_Il2CppArray2(privateKeyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, privateKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, publicKey: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Asn1Sequence3(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(11) fn ParsePrivateKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(12) fn ParsePublicKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AlgorithmIdentifier_Asn1Encodable0(privateKeyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, privateKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_AlgorithmIdentifier_Asn1Encodable_Asn1Set1(privateKeyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, privateKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn _ctor_AlgorithmIdentifier_Asn1Encodable_Asn1Set_Il2CppArray2(privateKeyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, privateKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, publicKey: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Asn1Sequence3(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            virtual(7) fn get_Attributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            virtual(8) fn get_HasPublicKey() -> bool;
            virtual(9) fn get_PrivateKeyAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            virtual(10) fn get_PrivateKeyData() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            virtual(13) fn get_PublicKeyData() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            virtual(6) fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
