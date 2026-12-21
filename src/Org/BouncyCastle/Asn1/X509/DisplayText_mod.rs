use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+DisplayText")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "DisplayText", feature = "Org+BouncyCastle+Asn1+X509+DisplayText")]
    class DisplayText: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub contentType: i32,
            pub contents: __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1String>,
        }
        consts {
            ContentTypeBmpString: i32 = 1i32;
            ContentTypeIA5String: i32 = 0i32;
            ContentTypeUtf8String: i32 = 2i32;
            ContentTypeVisibleString: i32 = 3i32;
            DisplayTextMaximumSize: i32 = 200i32;
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DisplayText>;
            inst fn GetString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_IAsn1String2(contents: __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1String>);
            ctor fn New_Il2CppString1(text: __il::Gc<__il::Il2CppString>);
            ctor fn New_i32_Il2CppString0(_cordl_type: i32, text: __il::Gc<__il::Il2CppString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_IAsn1String2(contents: __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1String>) = ".ctor";
            inst fn _ctor_Il2CppString1(text: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_Il2CppString0(_cordl_type: i32, text: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
