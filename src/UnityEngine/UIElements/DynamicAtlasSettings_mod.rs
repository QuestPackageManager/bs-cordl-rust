use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DynamicAtlasSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DynamicAtlasSettings", feature = "UnityEngine+UIElements+DynamicAtlasSettings")]
    class DynamicAtlasSettings: __il::Il2CppObject {
        fields {
            pub m_MinAtlasSize: i32,
            pub m_MaxAtlasSize: i32,
            pub m_MaxSubTextureSize: i32,
            pub m_ActiveFilters: crate::UnityEngine::UIElements::DynamicAtlasFilters,
            pub m_CustomFilter: __il::Gc<crate::UnityEngine::UIElements::DynamicAtlasCustomFilter>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_activeFilters() -> crate::UnityEngine::UIElements::DynamicAtlasFilters;
            inst fn get_customFilter() -> __il::Gc<crate::UnityEngine::UIElements::DynamicAtlasCustomFilter>;
            static fn get_defaultFilters() -> crate::UnityEngine::UIElements::DynamicAtlasFilters;
            static fn get_defaults() -> __il::Gc<crate::UnityEngine::UIElements::DynamicAtlasSettings>;
            inst fn get_maxAtlasSize() -> i32;
            inst fn get_maxSubTextureSize() -> i32;
            inst fn get_minAtlasSize() -> i32;
            inst fn set_activeFilters(value: crate::UnityEngine::UIElements::DynamicAtlasFilters);
            inst fn set_customFilter(value: __il::Gc<crate::UnityEngine::UIElements::DynamicAtlasCustomFilter>);
            inst fn set_maxAtlasSize(value: i32);
            inst fn set_maxSubTextureSize(value: i32);
            inst fn set_minAtlasSize(value: i32);
        }
    }
}
