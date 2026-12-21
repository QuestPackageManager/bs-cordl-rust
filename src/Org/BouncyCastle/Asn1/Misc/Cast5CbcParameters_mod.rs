use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Misc+Cast5CbcParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Misc", "Cast5CbcParameters", feature = "Org+BouncyCastle+Asn1+Misc+Cast5CbcParameters")]
    class Cast5CbcParameters: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub keyLength: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub iv: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            inst fn GetIV() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Misc::Cast5CbcParameters>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray_i32_0(iv: __il::Gc<__il::Il2CppArray<u8>>, keyLength: i32);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_0(iv: __il::Gc<__il::Il2CppArray<u8>>, keyLength: i32) = ".ctor";
            inst fn get_KeyLength() -> i32;
        }
    }
}
