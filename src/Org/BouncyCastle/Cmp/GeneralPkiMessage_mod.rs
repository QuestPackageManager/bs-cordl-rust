use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cmp+GeneralPkiMessage")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cmp", "GeneralPkiMessage", feature = "Org+BouncyCastle+Cmp+GeneralPkiMessage")]
    class GeneralPkiMessage: __il::Il2CppObject {
        fields {
            pub pkiMessage: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiMessage>,
        }
        methods {
            ctor fn New_Il2CppArray1(encoding: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_PkiMessage0(pkiMessage: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiMessage>);
            static fn ParseBytes(encoding: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiMessage>;
            inst fn ToAsn1Structure() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiMessage>;
            inst fn _ctor_Il2CppArray1(encoding: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_PkiMessage0(pkiMessage: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiMessage>) = ".ctor";
            inst fn get_Body() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>;
            inst fn get_HasProtection() -> bool;
            inst fn get_Header() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>;
        }
    }
}
