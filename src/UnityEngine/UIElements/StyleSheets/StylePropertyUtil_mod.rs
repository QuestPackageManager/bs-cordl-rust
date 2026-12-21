use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StylePropertyUtil")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StylePropertyUtil", feature = "UnityEngine+UIElements+StyleSheets+StylePropertyUtil")]
    class StylePropertyUtil: __il::Il2CppObject {
        methods {
            static fn IsAnimatable(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> bool;
            static fn IsMatchingShorthand(shorthand: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> bool;
            static fn TryGetEnumIntValue(enumType: crate::UnityEngine::UIElements::StyleSheets::StyleEnumType, value: __il::Gc<__il::Il2CppString>, intValue: __il::ByRefMut<i32>) -> bool;
            static fn get_propertyNameToStylePropertyId() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::UIElements::StyleSheets::StylePropertyId>>;
            static fn get_stylePropertyIdToPropertyName() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, __il::Gc<__il::Il2CppString>>>;
        }
    }
}
