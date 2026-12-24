use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+PanelRaycaster")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "PanelRaycaster", feature = "Meta+XR+ImmersiveDebugger+UserInterface+PanelRaycaster")]
    class PanelRaycaster: crate::GlobalNamespace::OVRRaycaster, marker = UnityObject {
        methods {
            virtual(23) fn IsFocussed() -> bool;
            ctor fn New();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(24) fn OnPointerEnter(e: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn _ctor() = ".ctor";
            inst fn get_IsValid() -> bool;
        }
    }
}
