use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IsisMtt+Ocsp+RequestedCertificate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.IsisMtt.Ocsp", "RequestedCertificate", feature = "Org+BouncyCastle+Asn1+IsisMtt+Ocsp+RequestedCertificate")]
    class RequestedCertificate: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub cert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>,
            pub publicKeyCert: __il::Gc<__il::Il2CppArray<u8>>,
            pub attributeCert: __il::Gc<__il::Il2CppArray<u8>>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Asn1+IsisMtt+Ocsp+RequestedCertificate+Choice")]
            pub Choice = crate::Org::BouncyCastle::Asn1::IsisMtt::Ocsp::RequestedCertificate_Choice;
        }
        methods {
            inst fn GetCertificateBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::Ocsp::RequestedCertificate> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::Ocsp::RequestedCertificate> = "GetInstance";
            ctor fn New_Asn1TaggedObject0(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>);
            ctor fn New_RequestedCertificate_Choice_Il2CppArray2(_cordl_type: crate::Org::BouncyCastle::Asn1::IsisMtt::Ocsp::RequestedCertificate_Choice, certificateOctets: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_X509CertificateStructure1(certificate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1TaggedObject0(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) = ".ctor";
            inst fn _ctor_RequestedCertificate_Choice_Il2CppArray2(_cordl_type: crate::Org::BouncyCastle::Asn1::IsisMtt::Ocsp::RequestedCertificate_Choice, certificateOctets: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_X509CertificateStructure1(certificate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>) = ".ctor";
            inst fn get_Type() -> crate::Org::BouncyCastle::Asn1::IsisMtt::Ocsp::RequestedCertificate_Choice;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IsisMtt+Ocsp+RequestedCertificate+Choice")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.IsisMtt.Ocsp", "RequestedCertificate/Choice")]
    enum RequestedCertificate_Choice: i32 {
        AttributeCertificate = 1i32,
        Certificate = -1i32,
        PublicKeyCertificate = 0i32,
    }
}
