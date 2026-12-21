use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+CrlIdentifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "CrlIdentifier", feature = "Org+BouncyCastle+Asn1+Esf+CrlIdentifier")]
    class CrlIdentifier: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub crlIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub crlIssuedTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtcTime>,
            pub crlNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlIdentifier>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_X509Name_DateTime1(crlIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, crlIssuedTime: crate::System::DateTime);
            ctor fn New_X509Name_DateTime_BigInteger2(crlIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, crlIssuedTime: crate::System::DateTime, crlNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_X509Name_DateTime1(crlIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, crlIssuedTime: crate::System::DateTime) = ".ctor";
            inst fn _ctor_X509Name_DateTime_BigInteger2(crlIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, crlIssuedTime: crate::System::DateTime, crlNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_CrlIssuedTime() -> crate::System::DateTime;
            inst fn get_CrlIssuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn get_CrlNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
