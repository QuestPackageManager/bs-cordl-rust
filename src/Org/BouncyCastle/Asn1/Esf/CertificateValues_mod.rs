use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+CertificateValues")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "CertificateValues", feature = "Org+BouncyCastle+Asn1+Esf+CertificateValues")]
    class CertificateValues: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certificates: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            inst fn GetCertificates() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CertificateValues>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_IEnumerable2(certificates: __il::Gc<crate::System::Collections::IEnumerable>);
            ctor fn New_Il2CppArray1(certificates: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_IEnumerable2(certificates: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
            inst fn _ctor_Il2CppArray1(certificates: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>>>) = ".ctor";
        }
    }
}
