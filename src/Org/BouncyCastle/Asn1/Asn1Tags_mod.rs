use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1Tags")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1Tags", feature = "Org+BouncyCastle+Asn1+Asn1Tags")]
    class Asn1Tags: __il::Il2CppObject {
        consts {
            Application: i32 = 64i32;
            BitString: i32 = 3i32;
            BmpString: i32 = 30i32;
            Boolean: i32 = 1i32;
            Constructed: i32 = 32i32;
            Enumerated: i32 = 10i32;
            External: i32 = 8i32;
            GeneralString: i32 = 27i32;
            GeneralizedTime: i32 = 24i32;
            GraphicString: i32 = 25i32;
            IA5String: i32 = 22i32;
            Integer: i32 = 2i32;
            Null: i32 = 5i32;
            NumericString: i32 = 18i32;
            ObjectIdentifier: i32 = 6i32;
            OctetString: i32 = 4i32;
            PrintableString: i32 = 19i32;
            Sequence: i32 = 16i32;
            SequenceOf: i32 = 16i32;
            Set: i32 = 17i32;
            SetOf: i32 = 17i32;
            T61String: i32 = 20i32;
            Tagged: i32 = 128i32;
            UniversalString: i32 = 28i32;
            UtcTime: i32 = 23i32;
            Utf8String: i32 = 12i32;
            VideotexString: i32 = 21i32;
            VisibleString: i32 = 26i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
