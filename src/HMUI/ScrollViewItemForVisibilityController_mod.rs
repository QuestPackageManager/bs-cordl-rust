use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ScrollViewItemForVisibilityController")]
cordl_type! {
    #[il2cpp("HMUI", "ScrollViewItemForVisibilityController", feature = "HMUI+ScrollViewItemForVisibilityController")]
    class ScrollViewItemForVisibilityController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            inst fn GetWorldCorners(fourCornersArray: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
