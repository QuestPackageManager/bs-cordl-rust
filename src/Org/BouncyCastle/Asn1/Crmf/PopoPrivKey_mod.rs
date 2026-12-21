use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+PopoPrivKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "PopoPrivKey", feature = "Org+BouncyCastle+Asn1+Crmf+PopoPrivKey")]
    class PopoPrivKey: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub tagNo: i32,
            pub obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        consts {
            agreeMAC: i32 = 3i32;
            dhMAC: i32 = 2i32;
            encryptedKey: i32 = 4i32;
            subsequentMessage: i32 = 1i32;
            thisMessage: i32 = 0i32;
        }
        methods {
            static fn GetInstance(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoPrivKey>;
            ctor fn New_Asn1TaggedObject0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>);
            ctor fn New_SubsequentMessage1(msg: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::SubsequentMessage>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1TaggedObject0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) = ".ctor";
            inst fn _ctor_SubsequentMessage1(msg: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::SubsequentMessage>) = ".ctor";
            virtual(6) fn get_Type() -> i32;
            virtual(7) fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
