use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+PolicyQualifierInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "PolicyQualifierInfo", feature = "Org+BouncyCastle+Asn1+X509+PolicyQualifierInfo")]
    class PolicyQualifierInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub policyQualifierId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub qualifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyQualifierInfo>;
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1Encodable0(policyQualifierId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, qualifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_Il2CppString1(cps: __il::Gc<__il::Il2CppString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Encodable0(policyQualifierId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, qualifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_Il2CppString1(cps: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(6) fn get_PolicyQualifierId() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            virtual(7) fn get_Qualifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
