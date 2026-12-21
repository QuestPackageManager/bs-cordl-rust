use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+CertificatePair")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "CertificatePair", feature = "Org+BouncyCastle+Asn1+X509+CertificatePair")]
    class CertificatePair: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub forward: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>,
            pub reverse: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificatePair>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_X509CertificateStructure_X509CertificateStructure1(forward: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>, reverse: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_X509CertificateStructure_X509CertificateStructure1(forward: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>, reverse: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>) = ".ctor";
            inst fn get_Forward() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>;
            inst fn get_Reverse() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>;
        }
    }
}
