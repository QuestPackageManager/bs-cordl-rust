use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+SignerAttribute")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "SignerAttribute", feature = "Org+BouncyCastle+Asn1+Esf+SignerAttribute")]
    class SignerAttribute: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub claimedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub certifiedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificate>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::SignerAttribute>;
            ctor fn New_Asn1Sequence1(claimedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_AttributeCertificate2(certifiedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificate>);
            ctor fn New_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(claimedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_AttributeCertificate2(certifiedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificate>) = ".ctor";
            inst fn _ctor_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(7) fn get_CertifiedAttributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificate>;
            virtual(6) fn get_ClaimedAttributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
        }
    }
}
