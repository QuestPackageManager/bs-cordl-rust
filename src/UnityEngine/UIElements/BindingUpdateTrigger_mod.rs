use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindingUpdateTrigger")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindingUpdateTrigger")]
    enum BindingUpdateTrigger: i32 {
        EveryUpdate = 2i32,
        OnSourceChanged = 1i32,
        WhenDirty = 0i32,
    }
}
