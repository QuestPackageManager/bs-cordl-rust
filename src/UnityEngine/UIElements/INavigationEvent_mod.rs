use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+INavigationEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "INavigationEvent", feature = "UnityEngine+UIElements+INavigationEvent")]
    interface INavigationEvent {
        methods {
            virtual(1) fn get_altKey() -> bool;
            virtual(0) fn get_shiftKey() -> bool;
        }
    }
}
