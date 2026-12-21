use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+IssuerSerial")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "IssuerSerial", feature = "Org+BouncyCastle+Asn1+X509+IssuerSerial")]
    class IssuerSerial: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>,
            pub serial: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub issuerUid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial> = "GetInstance";
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_GeneralNames_DerInteger1(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, serial: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_GeneralNames_DerInteger1(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, serial: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>) = ".ctor";
            inst fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>;
            inst fn get_IssuerUid() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            inst fn get_Serial() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
