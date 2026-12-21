use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+KeySpecificInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "KeySpecificInfo", feature = "Org+BouncyCastle+Asn1+X9+KeySpecificInfo")]
    class KeySpecificInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub counter: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1OctetString0(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, counter: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1OctetString0(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, counter: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn get_Algorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_Counter() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
        }
    }
}
