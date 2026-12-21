use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+TimeStampTokenEvidence")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "TimeStampTokenEvidence", feature = "Org+BouncyCastle+Asn1+Cms+TimeStampTokenEvidence")]
    class TimeStampTokenEvidence: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub timeStampAndCrls: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampAndCrl>>>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampTokenEvidence> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampTokenEvidence> = "GetInstance";
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray0(timeStampAndCrls: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampAndCrl>>>);
            ctor fn New_TimeStampAndCrl1(timeStampAndCrl: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampAndCrl>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(6) fn ToTimeStampAndCrlArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampAndCrl>>>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray0(timeStampAndCrls: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampAndCrl>>>) = ".ctor";
            inst fn _ctor_TimeStampAndCrl1(timeStampAndCrl: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampAndCrl>) = ".ctor";
        }
    }
}
