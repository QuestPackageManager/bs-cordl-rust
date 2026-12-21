use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityScenesHelper")]
cordl_type! {
    #[il2cpp("", "UnityScenesHelper", feature = "UnityScenesHelper")]
    class UnityScenesHelper: __il::Il2CppObject {
        methods {
            static fn GetComponentsInScene<T>(scene: crate::UnityEngine::SceneManagement::Scene, components: __il::Gc<crate::System::Collections::Generic::List_1<T>>, includeInactive: bool);
            static fn SetActiveRootObjectsInScene(scene: crate::UnityEngine::SceneManagement::Scene, active: bool);
        }
    }
}
