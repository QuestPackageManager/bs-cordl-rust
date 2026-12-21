use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirrorType")]
cordl_type! {
    #[il2cpp("", "MirrorType")]
    enum MirrorType: i32 {
        FakeMirror = 1i32,
        None = 0i32,
        RenderedMirror = 2i32,
    }
}
