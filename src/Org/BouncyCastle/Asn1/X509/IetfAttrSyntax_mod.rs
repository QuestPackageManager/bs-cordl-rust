use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+IetfAttrSyntax")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "IetfAttrSyntax", feature = "Org+BouncyCastle+Asn1+X509+IetfAttrSyntax")]
    class IetfAttrSyntax: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub policyAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>,
            pub values: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>,
            pub valueChoice: i32,
        }
        consts {
            ValueOctets: i32 = 1i32;
            ValueOid: i32 = 2i32;
            ValueUtf8: i32 = 3i32;
        }
        methods {
            inst fn GetValues() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_PolicyAuthority() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>;
            inst fn get_ValueType() -> i32;
        }
    }
}
