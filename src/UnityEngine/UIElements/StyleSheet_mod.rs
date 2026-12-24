use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheet")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleSheet", feature = "UnityEngine+UIElements+StyleSheet")]
    class StyleSheet: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_RequiresRebuild: bool,
            pub m_ImportedWithErrors: bool,
            pub m_ImportedWithWarnings: bool,
            pub m_Rules: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleRule>>>,
            pub floats: __il::Gc<__il::Il2CppArray<f32>>,
            pub dimensions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSheets::Dimension>>,
            pub colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
            pub strings: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub assets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>,
            pub imports: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSheet_ImportStruct>>,
            pub m_FlattenedImportedStyleSheets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StyleSheet>>>,
            pub m_ContentHash: i32,
            pub scalableImages: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSheets::ScalableImage>>,
            pub m_Tables: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>>>>>,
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
            #[cfg(feature = "UnityEngine+UIElements+StyleSheet+RebuildOptions")]
            pub RebuildOptions = crate::UnityEngine::UIElements::StyleSheet_RebuildOptions;
        }
        methods {
            inst fn AddRuleAtIndex_Il2CppString1(index: i32, selector: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::StyleRule> = "AddRuleAtIndex";
            inst fn AddRuleAtIndex_i32_0(index: i32) -> __il::Gc<crate::UnityEngine::UIElements::StyleRule> = "AddRuleAtIndex";
            inst fn AddRule_0() -> __il::Gc<crate::UnityEngine::UIElements::StyleRule> = "AddRule";
            inst fn AddRule_Il2CppString1(selector: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::StyleRule> = "AddRule";
            inst fn AddValueToArray<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, value: T) -> i32;
            inst fn AddValue_Color4(value: crate::UnityEngine::Color) -> i32 = "AddValue";
            inst fn AddValue_Dimension3(value: crate::UnityEngine::UIElements::StyleSheets::Dimension) -> i32 = "AddValue";
            inst fn AddValue_Enum8(value: __il::Gc<crate::System::Enum>) -> i32 = "AddValue";
            inst fn AddValue_Il2CppString6(value: __il::Gc<__il::Il2CppString>) -> i32 = "AddValue";
            inst fn AddValue_Object7(value: __il::Gc<crate::UnityEngine::Object>) -> i32 = "AddValue";
            inst fn AddValue_ScalableImage5(value: crate::UnityEngine::UIElements::StyleSheets::ScalableImage) -> i32 = "AddValue";
            inst fn AddValue_StyleValueFunction1(function: crate::UnityEngine::UIElements::StyleValueFunction) -> i32 = "AddValue";
            inst fn AddValue_StyleValueKeyword0(keyword: crate::UnityEngine::UIElements::StyleValueKeyword) -> i32 = "AddValue";
            inst fn AddValue_f32_2(value: f32) -> i32 = "AddValue";
            inst fn CheckAccess<T>(list: __il::Gc<__il::Il2CppArray<T>>, _cordl_type: crate::UnityEngine::UIElements::StyleValueType, handle: crate::UnityEngine::UIElements::StyleValueHandle) -> T;
            inst fn FlattenImportedStyleSheetsRecursive_0() = "FlattenImportedStyleSheetsRecursive";
            inst fn FlattenImportedStyleSheetsRecursive_StyleSheet1(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>) = "FlattenImportedStyleSheetsRecursive";
            inst fn InsertValueInArray<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, index: i32, value: T) -> i32;
            inst fn MarkAsChanged();
            ctor fn New();
            virtual(4) fn OnEnable();
            inst fn ReadAngle(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::UIElements::Angle;
            inst fn ReadAssetReference(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<crate::UnityEngine::Object>;
            inst fn ReadColor(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::Color;
            inst fn ReadDimension(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::UIElements::StyleSheets::Dimension;
            inst fn ReadEnum_StyleValueHandle0(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<__il::Il2CppString> = "ReadEnum";
            inst fn ReadEnum_StyleValueHandle1<TEnum>(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> TEnum = "ReadEnum";
            inst fn ReadFloat(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> f32;
            inst fn ReadFunction(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::UIElements::StyleValueFunction;
            inst fn ReadFunctionName(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadKeyword(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::UIElements::StyleValueKeyword;
            inst fn ReadLength(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::UIElements::Length;
            inst fn ReadMissingAssetReferenceUrl(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadResourcePath(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadScalableImage(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::UIElements::StyleSheets::ScalableImage;
            inst fn ReadString(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadStylePropertyName(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::UIElements::StylePropertyName;
            inst fn ReadTimeValue(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> crate::UnityEngine::UIElements::TimeValue;
            inst fn ReadVariable(handle: crate::UnityEngine::UIElements::StyleValueHandle) -> __il::Gc<__il::Il2CppString>;
            inst fn RebuildIfNecessary();
            inst fn RemoveRule_StyleRule0(rule: __il::Gc<crate::UnityEngine::UIElements::StyleRule>) -> bool = "RemoveRule";
            inst fn RemoveRule_i32_1(ruleIndex: i32) = "RemoveRule";
            inst fn RequestRebuild(options: crate::UnityEngine::UIElements::StyleSheet_RebuildOptions);
            inst fn SetRules(newRules: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleRule>>>);
            inst fn SetupReferences();
            inst fn TryCheckAccess<T>(list: __il::Gc<__il::Il2CppArray<T>>, _cordl_type: crate::UnityEngine::UIElements::StyleValueType, handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<T>) -> bool;
            inst fn TryReadAngle(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<crate::UnityEngine::UIElements::Angle>) -> bool;
            inst fn TryReadAssetReference(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<__il::Gc<crate::UnityEngine::Object>>) -> bool;
            inst fn TryReadColor(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<crate::UnityEngine::Color>) -> bool;
            inst fn TryReadDimension(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleSheets::Dimension>) -> bool;
            inst fn TryReadEnum_StyleValueHandle_ByRefMut0(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool = "TryReadEnum";
            inst fn TryReadEnum_StyleValueHandle_ByRefMut1<TEnum>(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<TEnum>) -> bool = "TryReadEnum";
            inst fn TryReadFloat(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<f32>) -> bool;
            inst fn TryReadFunction(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueFunction>) -> bool;
            inst fn TryReadKeyword(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueKeyword>) -> bool;
            inst fn TryReadLength(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<crate::UnityEngine::UIElements::Length>) -> bool;
            inst fn TryReadMissingAssetReferenceUrl(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn TryReadResourcePath(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn TryReadScalableImage(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleSheets::ScalableImage>) -> bool;
            inst fn TryReadString(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn TryReadStylePropertyName(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<crate::UnityEngine::UIElements::StylePropertyName>) -> bool;
            inst fn TryReadTimeValue(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<crate::UnityEngine::UIElements::TimeValue>) -> bool;
            inst fn TryReadVariable(handle: crate::UnityEngine::UIElements::StyleValueHandle, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn WriteAngle(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, value: crate::UnityEngine::UIElements::Angle);
            inst fn WriteAssetReference(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, value: __il::Gc<crate::UnityEngine::Object>);
            inst fn WriteColor(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, color: crate::UnityEngine::Color);
            inst fn WriteCommaSeparator(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>);
            inst fn WriteDimension(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, dimension: crate::UnityEngine::UIElements::StyleSheets::Dimension);
            inst fn WriteEnum<TEnum>(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, value: TEnum);
            inst fn WriteEnumAsString(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, valueStr: __il::Gc<__il::Il2CppString>);
            inst fn WriteFloat(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, value: f32);
            inst fn WriteFunction(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, function: crate::UnityEngine::UIElements::StyleValueFunction);
            inst fn WriteKeyword(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, value: crate::UnityEngine::UIElements::StyleValueKeyword);
            inst fn WriteLength(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, value: crate::UnityEngine::UIElements::Length);
            inst fn WriteMissingAssetReferenceUrl(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, assetReference: __il::Gc<__il::Il2CppString>);
            inst fn WriteResourcePath(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, resourcePath: __il::Gc<__il::Il2CppString>);
            inst fn WriteScalableImage(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, scalableImage: crate::UnityEngine::UIElements::StyleSheets::ScalableImage);
            inst fn WriteString(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, value: __il::Gc<__il::Il2CppString>);
            inst fn WriteStylePropertyName(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, propertyName: crate::UnityEngine::UIElements::StylePropertyName);
            inst fn WriteTimeValue(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, value: crate::UnityEngine::UIElements::TimeValue);
            inst fn WriteVariable(handle: __il::ByRefMut<crate::UnityEngine::UIElements::StyleValueHandle>, variableName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            inst fn get_contentHash() -> i32;
            inst fn get_flattenedRecursiveImports() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StyleSheet>>>;
            inst fn get_importedWithErrors() -> bool;
            inst fn get_importedWithWarnings() -> bool;
            inst fn get_isDefaultStyleSheet() -> bool;
            inst fn get_rules() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleRule>>>;
            inst fn get_tables() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>>>>>;
            inst fn set_contentHash(value: i32);
            inst fn set_importedWithErrors(value: bool);
            inst fn set_importedWithWarnings(value: bool);
            inst fn set_isDefaultStyleSheet(value: bool);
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheet+RebuildOptions")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleSheet/RebuildOptions")]
    enum StyleSheet_RebuildOptions: i32 {
        None = 0i32,
        Synchronous = 1i32,
    }
}
