use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+AttCertIssuer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "AttCertIssuer", feature = "Org+BouncyCastle+Asn1+X509+AttCertIssuer")]
    class AttCertIssuer: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
            pub choiceObj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttCertIssuer> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttCertIssuer> = "GetInstance";
            ctor fn New_GeneralNames0(names: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>);
            ctor fn New_V2Form1(v2Form: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::V2Form>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_GeneralNames0(names: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>) = ".ctor";
            inst fn _ctor_V2Form1(v2Form: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::V2Form>) = ".ctor";
            inst fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
