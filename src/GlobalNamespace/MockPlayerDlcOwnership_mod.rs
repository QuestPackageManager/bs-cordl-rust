use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerDlcOwnership")]
cordl_type! {
    #[il2cpp("", "MockPlayerDlcOwnership")]
    enum MockPlayerDlcOwnership: i32 {
        FreeSongsOnly = 1i32,
        SameAsLocalPlayer = 0i32,
    }
}
