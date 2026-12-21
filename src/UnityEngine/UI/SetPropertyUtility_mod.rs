use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+SetPropertyUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "SetPropertyUtility", feature = "UnityEngine+UI+SetPropertyUtility")]
    class SetPropertyUtility: __il::Il2CppObject {
        methods {
            static fn SetClass<T>(currentValue: __il::ByRefMut<T>, newValue: T) -> bool;
            static fn SetColor(currentValue: __il::ByRefMut<crate::UnityEngine::Color>, newValue: crate::UnityEngine::Color) -> bool;
            static fn SetStruct<T>(currentValue: __il::ByRefMut<T>, newValue: T) -> bool;
        }
    }
}
