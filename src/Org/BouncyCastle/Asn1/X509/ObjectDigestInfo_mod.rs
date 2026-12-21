use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+ObjectDigestInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "ObjectDigestInfo", feature = "Org+BouncyCastle+Asn1+X509+ObjectDigestInfo")]
    class ObjectDigestInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub digestedObjectType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerEnumerated>,
            pub otherObjectTypeID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub digestAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub objectDigest: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        consts {
            OtherObjectDigest: i32 = 2i32;
            PublicKey: i32 = 0i32;
            PublicKeyCert: i32 = 1i32;
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ObjectDigestInfo> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ObjectDigestInfo> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_i32_Il2CppString_AlgorithmIdentifier_Il2CppArray0(digestedObjectType: i32, otherObjectTypeID: __il::Gc<__il::Il2CppString>, digestAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, objectDigest: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_i32_Il2CppString_AlgorithmIdentifier_Il2CppArray0(digestedObjectType: i32, otherObjectTypeID: __il::Gc<__il::Il2CppString>, digestAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, objectDigest: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_DigestAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_DigestedObjectType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerEnumerated>;
            inst fn get_ObjectDigest() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            inst fn get_OtherObjectTypeID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
