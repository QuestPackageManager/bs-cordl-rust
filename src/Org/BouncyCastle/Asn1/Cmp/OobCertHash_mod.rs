use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+OobCertHash")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "OobCertHash", feature = "Org+BouncyCastle+Asn1+Cmp+OobCertHash")]
    class OobCertHash: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub hashAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub certId: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertId>,
            pub hashVal: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::OobCertHash>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            virtual(7) fn get_CertID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertId>;
            virtual(6) fn get_HashAlg() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
