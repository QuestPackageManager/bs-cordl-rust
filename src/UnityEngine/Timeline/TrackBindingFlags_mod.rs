use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TrackBindingFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TrackBindingFlags")]
    enum TrackBindingFlags: i32 {
        None = 0i32,
        All = 1i32,
        ;
        AllowCreateComponent = All,
    }
}
