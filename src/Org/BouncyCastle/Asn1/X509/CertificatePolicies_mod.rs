use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+CertificatePolicies")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "CertificatePolicies", feature = "Org+BouncyCastle+Asn1+X509+CertificatePolicies")]
    class CertificatePolicies: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub policyInformation: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>>,
        }
        methods {
            static fn Copy(policyInfo: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>>;
            static fn FromExtensions(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificatePolicies>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificatePolicies> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificatePolicies> = "GetInstance";
            virtual(6) fn GetPolicyInformation_0() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>> = "GetPolicyInformation";
            virtual(7) fn GetPolicyInformation_DerObjectIdentifier1(policyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation> = "GetPolicyInformation";
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray1(policyInformation: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>>);
            ctor fn New_PolicyInformation0(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray1(policyInformation: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>>) = ".ctor";
            inst fn _ctor_PolicyInformation0(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>) = ".ctor";
        }
    }
}
