use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CustomTimelineTween")]
cordl_type! {
    #[il2cpp("", "CustomTimelineTween", feature = "CustomTimelineTween")]
    class CustomTimelineTween: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub transforms: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub startPositions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
        }
        methods {
            ctor fn New();
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
        }
    }
}
