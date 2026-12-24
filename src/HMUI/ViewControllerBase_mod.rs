use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ViewControllerBase")]
cordl_type! {
    #[il2cpp("HMUI", "ViewControllerBase", feature = "HMUI+ViewControllerBase")]
    class ViewControllerBase: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub didActivateEvent: __il::Gc<crate::HMUI::ViewControllerBase_DidActivateDelegate>,
            pub didDeactivateEvent: __il::Gc<crate::HMUI::ViewControllerBase_DidDeactivateDelegate>,
        }
        types {
            #[cfg(feature = "HMUI+ViewControllerBase+DidActivateDelegate")]
            pub DidActivateDelegate = crate::HMUI::ViewControllerBase_DidActivateDelegate;
            #[cfg(feature = "HMUI+ViewControllerBase+DidDeactivateDelegate")]
            pub DidDeactivateDelegate = crate::HMUI::ViewControllerBase_DidDeactivateDelegate;
        }
        methods {
            inst fn CallDidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn CallDidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didActivateEvent(value: __il::Gc<crate::HMUI::ViewControllerBase_DidActivateDelegate>);
            inst fn add_didDeactivateEvent(value: __il::Gc<crate::HMUI::ViewControllerBase_DidDeactivateDelegate>);
            inst fn remove_didActivateEvent(value: __il::Gc<crate::HMUI::ViewControllerBase_DidActivateDelegate>);
            inst fn remove_didDeactivateEvent(value: __il::Gc<crate::HMUI::ViewControllerBase_DidDeactivateDelegate>);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+ViewControllerBase+DidActivateDelegate")]
cordl_type! {
    #[il2cpp("HMUI", "ViewControllerBase/DidActivateDelegate", feature = "HMUI+ViewControllerBase+DidActivateDelegate")]
    class ViewControllerBase_DidActivateDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+ViewControllerBase+DidDeactivateDelegate")]
cordl_type! {
    #[il2cpp("HMUI", "ViewControllerBase/DidDeactivateDelegate", feature = "HMUI+ViewControllerBase+DidDeactivateDelegate")]
    class ViewControllerBase_DidDeactivateDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(removedFromHierarchy: bool, screenSystemDisabling: bool, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(removedFromHierarchy: bool, screenSystemDisabling: bool);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
