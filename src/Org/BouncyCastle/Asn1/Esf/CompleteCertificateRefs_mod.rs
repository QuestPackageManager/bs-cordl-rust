use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+CompleteCertificateRefs")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "CompleteCertificateRefs", feature = "Org+BouncyCastle+Asn1+Esf+CompleteCertificateRefs")]
    class CompleteCertificateRefs: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub otherCertIDs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CompleteCertificateRefs>;
            inst fn GetOtherCertIDs() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherCertID>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_IEnumerable2(otherCertIDs: __il::Gc<crate::System::Collections::IEnumerable>);
            ctor fn New_Il2CppArray1(otherCertIDs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherCertID>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_IEnumerable2(otherCertIDs: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
            inst fn _ctor_Il2CppArray1(otherCertIDs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherCertID>>>) = ".ctor";
        }
    }
}
