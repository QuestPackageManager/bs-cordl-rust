use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+IssuerAndSerialNumber")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "IssuerAndSerialNumber", feature = "Org+BouncyCastle+Asn1+Pkcs+IssuerAndSerialNumber")]
    class IssuerAndSerialNumber: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub certSerialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::IssuerAndSerialNumber>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_X509Name_BigInteger1(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, certSerialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_X509Name_DerInteger2(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, certSerialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_X509Name_BigInteger1(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, certSerialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_X509Name_DerInteger2(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, certSerialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>) = ".ctor";
            inst fn get_CertificateSerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_Name() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
        }
    }
}
