use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpOnePassSignatureList")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpOnePassSignatureList", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpOnePassSignatureList")]
    class PgpOnePassSignatureList: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpObject {
        fields {
            pub sigs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpOnePassSignature>>>,
        }
        methods {
            inst fn Get(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpOnePassSignature>;
            ctor fn New_Il2CppArray0(sigs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpOnePassSignature>>>);
            ctor fn New_PgpOnePassSignature1(sig: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpOnePassSignature>);
            inst fn _ctor_Il2CppArray0(sigs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpOnePassSignature>>>) = ".ctor";
            inst fn _ctor_PgpOnePassSignature1(sig: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpOnePassSignature>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpOnePassSignature>;
            inst fn get_Size() -> i32;
        }
    }
}
