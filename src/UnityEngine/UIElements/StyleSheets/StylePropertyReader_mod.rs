use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StylePropertyReader")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StylePropertyReader", feature = "UnityEngine+UIElements+StyleSheets+StylePropertyReader")]
    class StylePropertyReader: __il::Il2CppObject {
        fields {
            pub m_Values: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue>>,
            pub m_ValueCount: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_Resolver: __il::Gc<crate::UnityEngine::UIElements::StyleVariableResolver>,
            pub m_Sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>,
            pub m_Properties: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleProperty>>>,
            pub _m_CurrentValueIndex_k__BackingField: i32,
            pub m_CurrentPropertyIndex: i32,
            pub _property_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::StyleProperty>,
            pub _propertyId_k__BackingField: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId,
            pub _valueCount_k__BackingField: i32,
            pub _dpiScaling_k__BackingField: f32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+StyleSheets+StylePropertyReader+GetCursorIdFunction")]
            pub GetCursorIdFunction = crate::UnityEngine::UIElements::StyleSheets::StylePropertyReader_GetCursorIdFunction;
        }
        methods {
            inst fn GetValue(index: i32) -> crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue;
            inst fn GetValueType(index: i32) -> crate::UnityEngine::UIElements::StyleValueType;
            inst fn IsKeyword(index: i32, keyword: crate::UnityEngine::UIElements::StyleValueKeyword) -> bool;
            inst fn IsValueType(index: i32, _cordl_type: crate::UnityEngine::UIElements::StyleValueType) -> bool;
            inst fn LoadProperties();
            inst fn MoveNextProperty() -> crate::UnityEngine::UIElements::StyleSheets::StylePropertyId;
            ctor fn New();
            static fn ReadAngle(value: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue) -> crate::UnityEngine::UIElements::Angle;
            inst fn ReadAsString(index: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn ReadAsset(index: i32) -> __il::Gc<crate::UnityEngine::Object>;
            inst fn ReadBackground(index: i32) -> crate::UnityEngine::UIElements::Background;
            inst fn ReadBackgroundPositionX(index: i32) -> crate::UnityEngine::UIElements::BackgroundPosition;
            inst fn ReadBackgroundPositionY(index: i32) -> crate::UnityEngine::UIElements::BackgroundPosition;
            inst fn ReadBackgroundPosition_BackgroundPositionKeyword0(index: i32, keyword: crate::UnityEngine::UIElements::BackgroundPositionKeyword) -> crate::UnityEngine::UIElements::BackgroundPosition = "ReadBackgroundPosition";
            static fn ReadBackgroundPosition_StylePropertyValue_StylePropertyValue_BackgroundPositionKeyword1(valCount: i32, val1: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val2: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, keyword: crate::UnityEngine::UIElements::BackgroundPositionKeyword) -> crate::UnityEngine::UIElements::BackgroundPosition = "ReadBackgroundPosition";
            static fn ReadBackgroundRepeat_StylePropertyValue_StylePropertyValue1(valCount: i32, val1: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val2: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue) -> crate::UnityEngine::UIElements::BackgroundRepeat = "ReadBackgroundRepeat";
            inst fn ReadBackgroundRepeat_i32_0(index: i32) -> crate::UnityEngine::UIElements::BackgroundRepeat = "ReadBackgroundRepeat";
            static fn ReadBackgroundSize_StylePropertyValue_StylePropertyValue1(valCount: i32, val1: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val2: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue) -> crate::UnityEngine::UIElements::BackgroundSize = "ReadBackgroundSize";
            inst fn ReadBackgroundSize_i32_0(index: i32) -> crate::UnityEngine::UIElements::BackgroundSize = "ReadBackgroundSize";
            inst fn ReadColor(index: i32) -> crate::UnityEngine::Color;
            static fn ReadCursor_StylePropertyValue_StylePropertyValue_StylePropertyValue_f32_1(valueCount: i32, val1: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val2: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val3: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, dpiScaling: f32) -> crate::UnityEngine::UIElements::Cursor = "ReadCursor";
            inst fn ReadCursor_i32_0(index: i32) -> crate::UnityEngine::UIElements::Cursor = "ReadCursor";
            static fn ReadEnum_StylePropertyValue1(enumType: crate::UnityEngine::UIElements::StyleSheets::StyleEnumType, value: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue) -> i32 = "ReadEnum";
            inst fn ReadEnum_i32_0(enumType: crate::UnityEngine::UIElements::StyleSheets::StyleEnumType, index: i32) -> i32 = "ReadEnum";
            inst fn ReadFloat(index: i32) -> f32;
            inst fn ReadFont(index: i32) -> __il::Gc<crate::UnityEngine::Font>;
            inst fn ReadFontDefinition(index: i32) -> crate::UnityEngine::UIElements::FontDefinition;
            inst fn ReadInt(index: i32) -> i32;
            inst fn ReadLength(index: i32) -> crate::UnityEngine::UIElements::Length;
            inst fn ReadListEasingFunction(list: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::EasingFunction>>, index: i32);
            inst fn ReadListFilterFunction(list: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, index: i32);
            inst fn ReadListStylePropertyName(list: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StylePropertyName>>, index: i32);
            inst fn ReadListTimeValue(list: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TimeValue>>, index: i32);
            inst fn ReadMaterialDefinition(index: i32) -> crate::UnityEngine::UIElements::MaterialDefinition;
            inst fn ReadRatio(index: i32) -> crate::UnityEngine::UIElements::StyleRatio;
            static fn ReadRotate_StylePropertyValue_StylePropertyValue_StylePropertyValue_StylePropertyValue1(valCount: i32, val1: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val2: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val3: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val4: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue) -> crate::UnityEngine::UIElements::Rotate = "ReadRotate";
            inst fn ReadRotate_i32_0(index: i32) -> crate::UnityEngine::UIElements::Rotate = "ReadRotate";
            static fn ReadScale_StylePropertyValue_StylePropertyValue_StylePropertyValue1(valCount: i32, val1: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val2: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val3: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue) -> crate::UnityEngine::UIElements::Scale = "ReadScale";
            inst fn ReadScale_i32_0(index: i32) -> crate::UnityEngine::UIElements::Scale = "ReadScale";
            static fn ReadTextAutoSize_StylePropertyValue_StylePropertyValue_StylePropertyValue1(valCount: i32, val1: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val2: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val3: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue) -> crate::UnityEngine::UIElements::TextAutoSize = "ReadTextAutoSize";
            inst fn ReadTextAutoSize_i32_0(index: i32) -> crate::UnityEngine::UIElements::TextAutoSize = "ReadTextAutoSize";
            static fn ReadTextShadow_StylePropertyValue_StylePropertyValue_StylePropertyValue_StylePropertyValue1(valCount: i32, val1: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val2: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val3: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val4: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue) -> crate::UnityEngine::UIElements::TextShadow = "ReadTextShadow";
            inst fn ReadTextShadow_i32_0(index: i32) -> crate::UnityEngine::UIElements::TextShadow = "ReadTextShadow";
            inst fn ReadTimeValue(index: i32) -> crate::UnityEngine::UIElements::TimeValue;
            static fn ReadTransformOriginEnum(value: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, isVertical: __il::ByRefMut<bool>, isHorizontal: __il::ByRefMut<bool>) -> crate::UnityEngine::UIElements::Length;
            static fn ReadTransformOrigin_StylePropertyValue_StylePropertyValue_StylePropertyValue1(valCount: i32, val1: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val2: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, zVvalue: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue) -> crate::UnityEngine::UIElements::TransformOrigin = "ReadTransformOrigin";
            inst fn ReadTransformOrigin_i32_0(index: i32) -> crate::UnityEngine::UIElements::TransformOrigin = "ReadTransformOrigin";
            static fn ReadTranslate_StylePropertyValue_StylePropertyValue_StylePropertyValue1(valCount: i32, val1: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val2: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, val3: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue) -> crate::UnityEngine::UIElements::Translate = "ReadTranslate";
            inst fn ReadTranslate_i32_0(index: i32) -> crate::UnityEngine::UIElements::Translate = "ReadTranslate";
            inst fn SetContext(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, selector: __il::Gc<crate::UnityEngine::UIElements::StyleComplexSelector>, varContext: __il::Gc<crate::UnityEngine::UIElements::StyleVariableContext>, dpiScaling: f32);
            inst fn SetCurrentProperty();
            inst fn SetInlineContext(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, properties: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleProperty>>>, dpiScaling: f32);
            static fn TryGetImageSourceFromValue(propertyValue: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, dpiScaling: f32, source: __il::ByRefMut<crate::UnityEngine::UIElements::StyleSheets::ImageSource>) -> bool;
            static fn TryReadEnum(enumType: crate::UnityEngine::UIElements::StyleSheets::StyleEnumType, value: crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue, intValue: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_dpiScaling() -> f32;
            inst fn get_m_CurrentValueIndex() -> i32;
            inst fn get_property() -> __il::Gc<crate::UnityEngine::UIElements::StyleProperty>;
            inst fn get_propertyId() -> crate::UnityEngine::UIElements::StyleSheets::StylePropertyId;
            inst fn get_valueCount() -> i32;
            inst fn set_dpiScaling(value: f32);
            inst fn set_m_CurrentValueIndex(value: i32);
            inst fn set_property(value: __il::Gc<crate::UnityEngine::UIElements::StyleProperty>);
            inst fn set_propertyId(value: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId);
            inst fn set_valueCount(value: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StylePropertyReader+GetCursorIdFunction"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StylePropertyReader/GetCursorIdFunction", feature = "UnityEngine+UIElements+StyleSheets+StylePropertyReader+GetCursorIdFunction")]
    class StylePropertyReader_GetCursorIdFunction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, handle: crate::UnityEngine::UIElements::StyleValueHandle) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
