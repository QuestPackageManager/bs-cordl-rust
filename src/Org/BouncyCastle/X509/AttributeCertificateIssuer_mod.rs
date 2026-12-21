use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+AttributeCertificateIssuer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "AttributeCertificateIssuer", feature = "Org+BouncyCastle+X509+AttributeCertificateIssuer")]
    class AttributeCertificateIssuer: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::X509::Store::IX509Selector,
            crate::System::ICloneable,
        }
        fields {
            pub form: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn GetPrincipals() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>>>;
            inst fn Match_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Match";
            inst fn Match_X509Certificate0(x509Cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> bool = "Match";
            inst fn MatchesDN(subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, targets: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>) -> bool;
            ctor fn New_AttCertIssuer0(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttCertIssuer>);
            ctor fn New_X509Name1(principal: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            inst fn _ctor_AttCertIssuer0(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttCertIssuer>) = ".ctor";
            inst fn _ctor_X509Name1(principal: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) = ".ctor";
        }
    }
}
