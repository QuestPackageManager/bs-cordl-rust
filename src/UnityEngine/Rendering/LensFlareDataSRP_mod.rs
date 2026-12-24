use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LensFlareDataSRP")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LensFlareDataSRP", feature = "UnityEngine+Rendering+LensFlareDataSRP")]
    class LensFlareDataSRP: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::LensFlareDataElementSRP>>>,
        }
        methods {
            inst fn HasAModulateByLightColorElement() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
