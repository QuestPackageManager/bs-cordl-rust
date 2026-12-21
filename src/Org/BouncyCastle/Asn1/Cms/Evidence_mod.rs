use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+Evidence")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "Evidence", feature = "Org+BouncyCastle+Asn1+Cms+Evidence")]
    class Evidence: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub tstEvidence: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampTokenEvidence>,
            pub otherEvidence: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Evidence> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Evidence> = "GetInstance";
            ctor fn New_Asn1TaggedObject1(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>);
            ctor fn New_TimeStampTokenEvidence0(tstEvidence: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampTokenEvidence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1TaggedObject1(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) = ".ctor";
            inst fn _ctor_TimeStampTokenEvidence0(tstEvidence: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampTokenEvidence>) = ".ctor";
            virtual(6) fn get_TstEvidence() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampTokenEvidence>;
        }
    }
}
