use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIPrefabBundle")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIPrefabBundle", feature = "UnityEngine+Rendering+UI+DebugUIPrefabBundle")]
    class DebugUIPrefabBundle: __il::Il2CppObject {
        fields {
            pub _cordl_type: __il::Gc<__il::Il2CppString>,
            pub prefab: __il::Gc<crate::UnityEngine::RectTransform>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
