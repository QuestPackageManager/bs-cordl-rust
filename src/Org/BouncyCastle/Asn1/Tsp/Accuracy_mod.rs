use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Tsp+Accuracy")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Tsp", "Accuracy", feature = "Org+BouncyCastle+Asn1+Tsp+Accuracy")]
    class Accuracy: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub seconds: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub millis: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub micros: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        consts {
            MaxMicros: i32 = 999i32;
            MaxMillis: i32 = 999i32;
            MinMicros: i32 = 1i32;
            MinMillis: i32 = 1i32;
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::Accuracy>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerInteger_DerInteger_DerInteger0(seconds: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, millis: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, micros: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerInteger_DerInteger_DerInteger0(seconds: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, millis: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, micros: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>) = ".ctor";
            inst fn get_Micros() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_Millis() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_Seconds() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
