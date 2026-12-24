use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+RaycastUITopLevelChecker")]
cordl_type! {
    #[il2cpp("HMUI", "RaycastUITopLevelChecker", feature = "HMUI+RaycastUITopLevelChecker")]
    class RaycastUITopLevelChecker: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub results: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>,
            pub _canvas: __il::Gc<crate::UnityEngine::Canvas>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isOnTop() -> bool;
        }
    }
}
