use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+OidTokenizer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "OidTokenizer", feature = "Org+BouncyCastle+Asn1+OidTokenizer")]
    class OidTokenizer: __il::Il2CppObject {
        fields {
            pub oid: __il::Gc<__il::Il2CppString>,
            pub index: i32,
        }
        methods {
            ctor fn New(oid: __il::Gc<__il::Il2CppString>);
            inst fn NextToken() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(oid: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_HasMoreTokens() -> bool;
        }
    }
}
