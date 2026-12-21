use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleProperty", feature = "UnityEngine+UIElements+StyleProperty")]
    class StyleProperty: __il::Il2CppObject {
        fields {
            pub m_Id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId,
            pub m_CustomName: __il::Gc<__il::Il2CppString>,
            pub m_Line: i32,
            pub m_Values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleValueHandle>>,
            pub requireVariableResolve: bool,
        }
        methods {
            inst fn CacheId(value: __il::Gc<__il::Il2CppString>);
            static fn ConvertDimensionToFilterFloat(dim: crate::UnityEngine::UIElements::StyleSheets::Dimension) -> f32;
            ctor fn New();
            static fn ToFilterFunctionType(function: crate::UnityEngine::UIElements::StyleValueFunction) -> crate::UnityEngine::UIElements::FilterFunctionType;
            inst fn TryGetMaterialDefinition(styleSheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, value: __il::ByRefMut<crate::UnityEngine::UIElements::MaterialDefinition>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_handleCount() -> i32;
            inst fn get_id() -> crate::UnityEngine::UIElements::StyleSheets::StylePropertyId;
            inst fn get_isCustomProperty() -> bool;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_values() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleValueHandle>>;
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_values(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleValueHandle>>);
        }
    }
}
