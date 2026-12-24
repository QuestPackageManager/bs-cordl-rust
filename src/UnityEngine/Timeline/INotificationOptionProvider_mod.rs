use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+INotificationOptionProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "INotificationOptionProvider", feature = "UnityEngine+Timeline+INotificationOptionProvider")]
    interface INotificationOptionProvider, contract = INotificationOptionProvider_Methods {
        methods {
            virtual(0) fn get_flags() -> crate::UnityEngine::Timeline::NotificationFlags;
        }
    }
}
