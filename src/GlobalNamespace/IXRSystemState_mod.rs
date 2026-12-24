use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IXRSystemState")]
cordl_type! {
    #[il2cpp("", "IXRSystemState", feature = "IXRSystemState")]
    interface IXRSystemState, contract = IXRSystemState_Methods {
        methods {
            virtual(0) fn AddListener(listener: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::XRSystemEventType>>, initialStateChecks: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::XRSystemEventType>>);
            virtual(5) fn IsAppFocusCurrentlyLost() -> bool;
            virtual(6) fn RefreshControllersReference();
            virtual(1) fn RemoveListener(listener: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::XRSystemEventType>>);
            virtual(4) fn get_hasHmdMounted() -> bool;
            virtual(2) fn get_hasInputFocus() -> bool;
            virtual(3) fn get_hasVrFocus() -> bool;
        }
    }
}
