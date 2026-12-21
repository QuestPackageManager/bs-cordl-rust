use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoVRInputModule")]
cordl_type! {
    #[il2cpp("", "NoVRInputModule", feature = "NoVRInputModule")]
    class NoVRInputModule: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IVRInputModule,
        }
        fields {
            pub onProcessMousePressEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub pointerDidClickEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_onProcessMousePressEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>);
            inst fn add_pointerDidClickEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>);
            inst fn remove_onProcessMousePressEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>);
            inst fn remove_pointerDidClickEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>);
        }
    }
}
