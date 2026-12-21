use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleRule")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleRule", feature = "UnityEngine+UIElements+StyleRule")]
    class StyleRule: __il::Il2CppObject {
        fields {
            pub m_ComplexSelectors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>>>,
            pub m_Properties: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleProperty>>>,
            pub line: i32,
            pub _styleSheet_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>,
            pub customPropertiesCount: i32,
        }
        methods {
            inst fn AddProperty(propertyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::StyleProperty>;
            inst fn AddSelector(selectorStr: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>;
            ctor fn New(styleSheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>);
            inst fn TryAddSelector(selectorStr: __il::Gc<__il::Il2CppString>, selector: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>>, error: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn _ctor(styleSheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>) = ".ctor";
            inst fn get_complexSelectors() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>>>;
            inst fn get_properties() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleProperty>>>;
            inst fn get_styleSheet() -> __il::Gc<crate::UnityEngine::UIElements::StyleSheet>;
            inst fn set_styleSheet(value: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>);
        }
    }
}
