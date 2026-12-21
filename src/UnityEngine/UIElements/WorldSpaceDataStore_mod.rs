use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+WorldSpaceDataStore")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "WorldSpaceDataStore", feature = "UnityEngine+UIElements+WorldSpaceDataStore")]
    class WorldSpaceDataStore: __il::Il2CppObject {
        methods {
            static fn ClearLocalBounds3DData(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn ClearWorldSpaceData(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn GetWorldSpaceData(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> crate::UnityEngine::UIElements::WorldSpaceData;
            static fn SetWorldSpaceData(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, data: crate::UnityEngine::UIElements::WorldSpaceData);
        }
    }
}
