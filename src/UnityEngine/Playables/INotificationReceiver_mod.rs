use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+INotificationReceiver")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "INotificationReceiver", feature = "UnityEngine+Playables+INotificationReceiver")]
    interface INotificationReceiver, contract = INotificationReceiver_Methods {
        methods {
            virtual(0) fn OnNotify(origin: crate::UnityEngine::Playables::Playable, notification: __il::Gc<crate::UnityEngine::Playables::INotification>, context: __il::Gc<__il::Il2CppObject>);
        }
    }
}
