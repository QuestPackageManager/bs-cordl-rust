use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+NotificationFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "NotificationFlags")]
    enum NotificationFlags: i16 {
        Retroactive = 2i16,
        TriggerInEditMode = 1i16,
        TriggerOnce = 4i16,
    }
}
