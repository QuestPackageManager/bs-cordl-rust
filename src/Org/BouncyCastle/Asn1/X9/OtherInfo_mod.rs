use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+OtherInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "OtherInfo", feature = "Org+BouncyCastle+Asn1+X9+OtherInfo")]
    class OtherInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub keyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::KeySpecificInfo>,
            pub partyAInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub suppPubInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_KeySpecificInfo_Asn1OctetString_Asn1OctetString0(keyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::KeySpecificInfo>, partyAInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, suppPubInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_KeySpecificInfo_Asn1OctetString_Asn1OctetString0(keyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::KeySpecificInfo>, partyAInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, suppPubInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn get_KeyInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::KeySpecificInfo>;
            inst fn get_PartyAInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_SuppPubInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
        }
    }
}
