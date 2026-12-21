use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+RaycasterManager")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "RaycasterManager", feature = "UnityEngine+EventSystems+RaycasterManager")]
    class RaycasterManager: __il::Il2CppObject {
        methods {
            static fn AddRaycaster(baseRaycaster: __il::Gc<crate::UnityEngine::EventSystems::BaseRaycaster>);
            static fn GetRaycasters() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::EventSystems::BaseRaycaster>>>;
            static fn RemoveRaycasters(baseRaycaster: __il::Gc<crate::UnityEngine::EventSystems::BaseRaycaster>);
        }
    }
}
