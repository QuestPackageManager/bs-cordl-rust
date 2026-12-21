use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+IUpdateReceiver")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement", "IUpdateReceiver", feature = "UnityEngine+ResourceManagement+IUpdateReceiver")]
    interface IUpdateReceiver {
        methods {
            virtual(0) fn Update(unscaledDeltaTime: f32);
        }
    }
}
