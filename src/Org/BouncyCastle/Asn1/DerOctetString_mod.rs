use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerOctetString")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerOctetString", feature = "Org+BouncyCastle+Asn1+DerOctetString")]
    class DerOctetString: crate::Org::BouncyCastle::Asn1::Asn1OctetString {
        methods {
            virtual(6) fn Encode_DerOutputStream0(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>) = "Encode";
            static fn Encode_Il2CppArray_i32_i32_1(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>, bytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) = "Encode";
            ctor fn New_Asn1Encodable2(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_IAsn1Convertible1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>);
            ctor fn New_Il2CppArray0(str: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_Asn1Encodable2(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_IAsn1Convertible1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>) = ".ctor";
            inst fn _ctor_Il2CppArray0(str: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
