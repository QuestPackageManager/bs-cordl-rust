use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpObject")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpObject", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpObject")]
    class PgpObject: __il::Il2CppObject, contract = PgpObject_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
