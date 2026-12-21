use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Misc+IdeaCbcPar")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Misc", "IdeaCbcPar", feature = "Org+BouncyCastle+Asn1+Misc+IdeaCbcPar")]
    class IdeaCbcPar: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub iv: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            inst fn GetIV() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Misc::IdeaCbcPar>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray0(iv: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray0(iv: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
