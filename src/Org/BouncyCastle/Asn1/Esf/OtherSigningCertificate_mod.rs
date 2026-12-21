use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+OtherSigningCertificate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "OtherSigningCertificate", feature = "Org+BouncyCastle+Asn1+Esf+OtherSigningCertificate")]
    class OtherSigningCertificate: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub policies: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            inst fn GetCerts() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherCertID>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherSigningCertificate>;
            inst fn GetPolicies() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_IEnumerable3(certs: __il::Gc<crate::System::Collections::IEnumerable>);
            ctor fn New_IEnumerable_IEnumerable4(certs: __il::Gc<crate::System::Collections::IEnumerable>, policies: __il::Gc<crate::System::Collections::IEnumerable>);
            ctor fn New_Il2CppArray1(certs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherCertID>>>);
            ctor fn New_Il2CppArray_Il2CppArray2(certs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherCertID>>>, policies: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_IEnumerable3(certs: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
            inst fn _ctor_IEnumerable_IEnumerable4(certs: __il::Gc<crate::System::Collections::IEnumerable>, policies: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
            inst fn _ctor_Il2CppArray1(certs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherCertID>>>) = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppArray2(certs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherCertID>>>, policies: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>>) = ".ctor";
        }
    }
}
