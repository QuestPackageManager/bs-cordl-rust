use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+X509NameTokenizer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "X509NameTokenizer", feature = "Org+BouncyCastle+Asn1+X509+X509NameTokenizer")]
    class X509NameTokenizer: __il::Il2CppObject {
        fields {
            pub value: __il::Gc<__il::Il2CppString>,
            pub index: i32,
            pub separator: __il::Il2CppChar,
            pub buffer: __il::Gc<crate::System::Text::StringBuilder>,
        }
        methods {
            inst fn HasMoreTokens() -> bool;
            ctor fn New_Il2CppChar1(oid: __il::Gc<__il::Il2CppString>, separator: __il::Il2CppChar);
            ctor fn New_Il2CppString0(oid: __il::Gc<__il::Il2CppString>);
            inst fn NextToken() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppChar1(oid: __il::Gc<__il::Il2CppString>, separator: __il::Il2CppChar) = ".ctor";
            inst fn _ctor_Il2CppString0(oid: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
