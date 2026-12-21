use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DynamicAtlasCustomFilter")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DynamicAtlasCustomFilter", feature = "UnityEngine+UIElements+DynamicAtlasCustomFilter")]
    class DynamicAtlasCustomFilter: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(texture: __il::Gc<crate::UnityEngine::Texture2D>, filtersToApply: __il::ByRefMut<crate::UnityEngine::UIElements::DynamicAtlasFilters>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
