use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+PolicyInformation")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "PolicyInformation", feature = "Org+BouncyCastle+Asn1+X509+PolicyInformation")]
    class PolicyInformation: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub policyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub policyQualifiers: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier1(policyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_DerObjectIdentifier_Asn1Sequence2(policyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, policyQualifiers: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier1(policyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Sequence2(policyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, policyQualifiers: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_PolicyIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_PolicyQualifiers() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
        }
    }
}
