use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Tsp+TimeStampRequestGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Tsp", "TimeStampRequestGenerator", feature = "Org+BouncyCastle+Tsp+TimeStampRequestGenerator")]
    class TimeStampRequestGenerator: __il::Il2CppObject {
        fields {
            pub reqPolicy: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub certReq: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>,
            pub extensions: __il::Gc<crate::System::Collections::IDictionary>,
            pub extOrdering: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            virtual(4) fn AddExtension_DerObjectIdentifier_Asn1Encodable2(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, critical: bool, extValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = "AddExtension";
            virtual(5) fn AddExtension_DerObjectIdentifier_Il2CppArray3(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, critical: bool, extValue: __il::Gc<__il::Il2CppArray<u8>>) = "AddExtension";
            inst fn AddExtension_Il2CppString_Asn1Encodable0(oid: __il::Gc<__il::Il2CppString>, critical: bool, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = "AddExtension";
            inst fn AddExtension_Il2CppString_Il2CppArray1(oid: __il::Gc<__il::Il2CppString>, critical: bool, value: __il::Gc<__il::Il2CppArray<u8>>) = "AddExtension";
            virtual(6) fn Generate_DerObjectIdentifier2(digestAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digest: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampRequest> = "Generate";
            virtual(7) fn Generate_DerObjectIdentifier_BigInteger3(digestAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, digest: __il::Gc<__il::Il2CppArray<u8>>, nonce: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampRequest> = "Generate";
            inst fn Generate_Il2CppString0(digestAlgorithm: __il::Gc<__il::Il2CppString>, digest: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampRequest> = "Generate";
            inst fn Generate_Il2CppString_BigInteger1(digestAlgorithmOid: __il::Gc<__il::Il2CppString>, digest: __il::Gc<__il::Il2CppArray<u8>>, nonce: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampRequest> = "Generate";
            ctor fn New();
            inst fn SetCertReq(certReq: bool);
            inst fn SetReqPolicy(reqPolicy: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
