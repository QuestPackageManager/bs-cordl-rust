use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockXRSystemState")]
cordl_type! {
    #[il2cpp("", "MockXRSystemState", feature = "MockXRSystemState")]
    class MockXRSystemState: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IXRSystemState,
        }
        methods {
            inst fn AddListener(listener: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::XRSystemEventType>>, initialStateChecks: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::XRSystemEventType>>);
            inst fn IsAppFocusCurrentlyLost() -> bool;
            ctor fn New();
            inst fn RefreshControllersReference();
            inst fn RemoveListener(listener: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::XRSystemEventType>>);
            inst fn _ctor() = ".ctor";
            inst fn get_hasHmdMounted() -> bool;
            inst fn get_hasInputFocus() -> bool;
            inst fn get_hasVrFocus() -> bool;
        }
    }
}
