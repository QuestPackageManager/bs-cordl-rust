use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+CertOrEncCert")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "CertOrEncCert", feature = "Org+BouncyCastle+Asn1+Cmp+CertOrEncCert")]
    class CertOrEncCert: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub certificate: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>,
            pub encryptedCert: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertOrEncCert>;
            ctor fn New_Asn1TaggedObject0(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>);
            ctor fn New_CmpCertificate1(certificate: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>);
            ctor fn New_EncryptedValue2(encryptedCert: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1TaggedObject0(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) = ".ctor";
            inst fn _ctor_CmpCertificate1(certificate: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>) = ".ctor";
            inst fn _ctor_EncryptedValue2(encryptedCert: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue>) = ".ctor";
            virtual(6) fn get_Certificate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>;
            virtual(7) fn get_EncryptedCert() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue>;
        }
    }
}
