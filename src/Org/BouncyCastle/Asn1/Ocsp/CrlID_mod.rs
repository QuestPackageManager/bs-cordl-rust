use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+CrlID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "CrlID", feature = "Org+BouncyCastle+Asn1+Ocsp+CrlID")]
    class CrlID: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub crlUrl: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>,
            pub crlNum: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub crlTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
        }
        methods {
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_CrlNum() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_CrlTime() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
            inst fn get_CrlUrl() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>;
        }
    }
}
