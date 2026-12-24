use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+INotification")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "INotification", feature = "UnityEngine+Playables+INotification")]
    interface INotification, contract = INotification_Methods {
        methods {
            virtual(0) fn get_id() -> crate::UnityEngine::PropertyName;
        }
    }
}
