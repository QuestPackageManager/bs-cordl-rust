use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+SigPolicyQualifierInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "SigPolicyQualifierInfo", feature = "Org+BouncyCastle+Asn1+Esf+SigPolicyQualifierInfo")]
    class SigPolicyQualifierInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub sigPolicyQualifierId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub sigQualifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::SigPolicyQualifierInfo>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1Encodable1(sigPolicyQualifierId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, sigQualifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Encodable1(sigPolicyQualifierId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, sigQualifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn get_SigPolicyQualifierId() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_SigQualifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
        }
    }
}
