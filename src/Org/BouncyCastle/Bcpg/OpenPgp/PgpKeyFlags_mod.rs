use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpKeyFlags")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpKeyFlags", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpKeyFlags")]
    class PgpKeyFlags: __il::Il2CppObject, contract = PgpKeyFlags_Methods {
        consts {
            CanCertify: i32 = 1i32;
            CanEncryptCommunications: i32 = 4i32;
            CanEncryptStorage: i32 = 8i32;
            CanSign: i32 = 2i32;
            MaybeShared: i32 = 128i32;
            MaybeSplit: i32 = 16i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
