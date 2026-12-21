use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpSignatureList")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpSignatureList", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpSignatureList")]
    class PgpSignatureList: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpObject {
        fields {
            pub sigs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>>>,
        }
        methods {
            inst fn Get(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>;
            ctor fn New_Il2CppArray0(sigs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>>>);
            ctor fn New_PgpSignature1(sig: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>);
            inst fn _ctor_Il2CppArray0(sigs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>>>) = ".ctor";
            inst fn _ctor_PgpSignature1(sig: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>;
            inst fn get_Size() -> i32;
        }
    }
}
