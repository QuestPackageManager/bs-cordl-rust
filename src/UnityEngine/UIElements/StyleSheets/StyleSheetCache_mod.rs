use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StyleSheetCache")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StyleSheetCache", feature = "UnityEngine+UIElements+StyleSheets+StyleSheetCache")]
    class StyleSheetCache: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+StyleSheets+StyleSheetCache+SheetHandleKey")]
            pub SheetHandleKey = crate::UnityEngine::UIElements::StyleSheets::StyleSheetCache_SheetHandleKey;
            #[cfg(feature = "UnityEngine+UIElements+StyleSheets+StyleSheetCache+SheetHandleKeyComparer")]
            pub SheetHandleKeyComparer = crate::UnityEngine::UIElements::StyleSheets::StyleSheetCache_SheetHandleKeyComparer;
        }
        methods {
            static fn GetPropertyId(rule: __il::Gc<crate::UnityEngine::UIElements::StyleRule>, index: i32) -> crate::UnityEngine::UIElements::StyleSheets::StylePropertyId;
            static fn GetPropertyIds_StyleRule1(rule: __il::Gc<crate::UnityEngine::UIElements::StyleRule>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSheets::StylePropertyId>> = "GetPropertyIds";
            static fn GetPropertyIds_StyleSheet_i32_0(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, ruleIndex: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSheets::StylePropertyId>> = "GetPropertyIds";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StyleSheetCache+SheetHandleKey")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StyleSheetCache/SheetHandleKey", feature = "UnityEngine+UIElements+StyleSheets+StyleSheetCache+SheetHandleKey")]
    struct StyleSheetCache_SheetHandleKey {
        fields {
            pub sheetInstanceID: i32,
            pub index: i32,
        }
        methods {
            inst fn _ctor(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, index: i32) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StyleSheetCache+SheetHandleKeyComparer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StyleSheetCache/SheetHandleKeyComparer", feature = "UnityEngine+UIElements+StyleSheets+StyleSheetCache+SheetHandleKeyComparer")]
    class StyleSheetCache_SheetHandleKeyComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<crate::UnityEngine::UIElements::StyleSheets::StyleSheetCache_SheetHandleKey>,
        }
        methods {
            inst fn Equals(x: crate::UnityEngine::UIElements::StyleSheets::StyleSheetCache_SheetHandleKey, y: crate::UnityEngine::UIElements::StyleSheets::StyleSheetCache_SheetHandleKey) -> bool;
            inst fn GetHashCode(key: crate::UnityEngine::UIElements::StyleSheets::StyleSheetCache_SheetHandleKey) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
