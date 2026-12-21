use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheet")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleSheet", feature = "UnityEngine+UIElements+StyleSheet")]
    class StyleSheet: crate::UnityEngine::ScriptableObject {
        fields {
            pub m_ImportedWithErrors: bool,
            pub m_ImportedWithWarnings: bool,
            pub m_Rules: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleRule>>>,
            pub m_ComplexSelectors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>>>,
            pub floats: __il::Gc<__il::Il2CppArray<f32>>,
            pub dimensions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSheets::Dimension>>,
            pub colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
            pub strings: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub assets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>,
            pub imports: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSheet_ImportStruct>>,
            pub m_FlattenedImportedStyleSheets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StyleSheet>>>,
            pub m_ContentHash: i32,
            pub scalableImages: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSheets::ScalableImage>>,
            pub tables: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>>>>>,
            pub nonEmptyTablesMask: i32,
            pub firstRootSelector: __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>,
            pub firstWildCardSelector: __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>,
            pub m_IsDefaultStyleSheet: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+StyleSheet+ImportStruct")]
            pub ImportStruct = crate::UnityEngine::UIElements::StyleSheet_ImportStruct;
            #[cfg(feature = "UnityEngine+UIElements+StyleSheet+OrderedSelectorType")]
            pub OrderedSelectorType = crate::UnityEngine::UIElements::StyleSheet_OrderedSelectorType;
        }
        methods {
            inst fn CheckAccess<T>(list: __il::Gc<__il::Il2CppArray<T>>, _cordl_type: crate::UnityEngine::UIElements::StyleValueType, handle: crate::UnityEngine::UIElements::StyleValueHandle) -> T;
            static fn CustomStartsWith(originalString: __il::Gc<__il::Il2CppString>, pattern: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn FlattenImportedStyleSheetsRecursive_0() = "FlattenImportedStyleSheetsRecursive";
            inst fn FlattenImportedStyleSheetsRecursive_StyleSheet1(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>) = "FlattenImportedStyleSheetsRecursive";
            ctor fn New();
            virtual(4) fn OnEnable();
            inst fn ReadAssetReference(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<crate::UnityEngine::Object>;
            inst fn ReadColor(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::Color;
            inst fn ReadDimension(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::UIElements::StyleSheets::Dimension;
            inst fn ReadEnum(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadFloat(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> f32;
            inst fn ReadFunction(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::UIElements::StyleValueFunction;
            inst fn ReadFunctionName(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadKeyword(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::UIElements::StyleValueKeyword;
            inst fn ReadMissingAssetReferenceUrl(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadResourcePath(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadScalableImage(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::UIElements::StyleSheets::ScalableImage;
            inst fn ReadString(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadVariable(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<__il::Il2CppString>;
            inst fn SetupReferences();
            inst fn TryCheckAccess<T>(list: __il::Gc<__il::Il2CppArray<T>>, _cordl_type: crate::UnityEngine::UIElements::StyleValueType, handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<T>) -> bool;
            inst fn TryReadAssetReference(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<__il::Gc<crate::UnityEngine::Object>>) -> bool;
            inst fn TryReadColor(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<crate::UnityEngine::Color>) -> bool;
            inst fn TryReadDimension(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleSheets::Dimension>) -> bool;
            inst fn TryReadEnum(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn TryReadFloat(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<f32>) -> bool;
            inst fn TryReadResourcePath(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn TryReadString(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn TryReadVariable(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_complexSelectors() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>>>;
            inst fn get_contentHash() -> i32;
            inst fn get_flattenedRecursiveImports() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StyleSheet>>>;
            inst fn get_importedWithErrors() -> bool;
            inst fn get_importedWithWarnings() -> bool;
            inst fn get_isDefaultStyleSheet() -> bool;
            inst fn get_rules() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleRule>>>;
            inst fn set_complexSelectors(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>>>);
            inst fn set_contentHash(value: i32);
            inst fn set_importedWithErrors(value: bool);
            inst fn set_importedWithWarnings(value: bool);
            inst fn set_isDefaultStyleSheet(value: bool);
            inst fn set_rules(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleRule>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheet+ImportStruct")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleSheet/ImportStruct", feature = "UnityEngine+UIElements+StyleSheet+ImportStruct")]
    struct StyleSheet_ImportStruct {
        fields {
            pub styleSheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>,
            pub mediaQueries: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheet+OrderedSelectorType")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleSheet/OrderedSelectorType")]
    enum StyleSheet_OrderedSelectorType: i32 {
        Class = 2i32,
        Length = 3i32,
        Name = 0i32,
        None = -1i32,
        Type = 1i32,
    }
}
