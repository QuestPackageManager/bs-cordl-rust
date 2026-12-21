use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+PkiStatus")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "PkiStatus")]
    enum PkiStatus: i32 {
        Granted = 0i32,
        GrantedWithMods = 1i32,
        KeyUpdateWarning = 6i32,
        Rejection = 2i32,
        RevocationNotification = 5i32,
        RevocationWarning = 4i32,
        Waiting = 3i32,
    }
}
