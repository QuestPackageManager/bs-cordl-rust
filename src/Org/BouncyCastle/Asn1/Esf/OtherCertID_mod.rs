use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+OtherCertID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "OtherCertID", feature = "Org+BouncyCastle+Asn1+Esf+OtherCertID")]
    class OtherCertID: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub otherCertHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>,
            pub issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherCertID>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_OtherHash1(otherCertHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>);
            ctor fn New_OtherHash_IssuerSerial2(otherCertHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>, issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_OtherHash1(otherCertHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>) = ".ctor";
            inst fn _ctor_OtherHash_IssuerSerial2(otherCertHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>, issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>) = ".ctor";
            inst fn get_IssuerSerial() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>;
            inst fn get_OtherCertHash() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>;
        }
    }
}
