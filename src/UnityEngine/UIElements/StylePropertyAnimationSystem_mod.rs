use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem")]
    class StylePropertyAnimationSystem: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::IStylePropertyAnimationSystem,
        }
        fields {
            pub m_CurrentTime: f64,
            pub m_Floats: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesFloat>,
            pub m_Ints: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesInt>,
            pub m_Lengths: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesLength>,
            pub m_Colors: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesColor>,
            pub m_Enums: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesEnum>,
            pub m_Backgrounds: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesBackground>,
            pub m_FontDefinitions: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesFontDefinition>,
            pub m_Fonts: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesFont>,
            pub m_TextShadows: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesTextShadow>,
            pub m_Scale: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesScale>,
            pub m_Rotate: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesRotate>,
            pub m_Ratio: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesRatio>,
            pub m_Translate: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesTranslate>,
            pub m_TransformOrigin: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesTransformOrigin>,
            pub m_BackgroundPosition: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesBackgroundPosition>,
            pub m_BackgroundRepeat: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesBackgroundRepeat>,
            pub m_BackgroundSize: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesBackgroundSize>,
            pub m_FilterFunctions: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesListFilterFunction>,
            pub m_MaterialDefinition: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesMaterialDefinition>,
            pub m_AllValues: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values>>>,
            pub m_PropertyToValues: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+AnimationDataSet_2")]
            pub AnimationDataSet_2<TTimingData, TStyleData> = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_AnimationDataSet_2<TTimingData, TStyleData>;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ElementPropertyPair")]
            pub ElementPropertyPair = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ElementPropertyPair;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+TransitionState")]
            pub TransitionState = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_TransitionState;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+Values")]
            pub Values = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesBackground")]
            pub ValuesBackground = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesBackground;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesBackgroundPosition")]
            pub ValuesBackgroundPosition = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesBackgroundPosition;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesBackgroundRepeat")]
            pub ValuesBackgroundRepeat = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesBackgroundRepeat;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesBackgroundSize")]
            pub ValuesBackgroundSize = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesBackgroundSize;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesColor")]
            pub ValuesColor = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesColor;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesDiscrete_1")]
            pub ValuesDiscrete_1<T> = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesDiscrete_1<T>;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesEnum")]
            pub ValuesEnum = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesEnum;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesFloat")]
            pub ValuesFloat = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesFloat;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesFont")]
            pub ValuesFont = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesFont;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesFontDefinition")]
            pub ValuesFontDefinition = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesFontDefinition;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesInt")]
            pub ValuesInt = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesInt;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesLength")]
            pub ValuesLength = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesLength;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesListFilterFunction")]
            pub ValuesListFilterFunction = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesListFilterFunction;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesMaterialDefinition")]
            pub ValuesMaterialDefinition = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesMaterialDefinition;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesRatio")]
            pub ValuesRatio = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesRatio;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesRotate")]
            pub ValuesRotate = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesRotate;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesScale")]
            pub ValuesScale = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesScale;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesTextShadow")]
            pub ValuesTextShadow = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesTextShadow;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesTransformOrigin")]
            pub ValuesTransformOrigin = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesTransformOrigin;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesTranslate")]
            pub ValuesTranslate = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesTranslate;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1")]
            pub Values_1<T> = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<T>;
        }
        methods {
            inst fn CancelAllAnimations_0() = "CancelAllAnimations";
            inst fn CancelAllAnimations_VisualElement1(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = "CancelAllAnimations";
            inst fn CancelAnimation(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId);
            inst fn CurrentTimeSeconds() -> f64;
            inst fn GetAllAnimations(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, propertyIds: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StylePropertyId>>);
            inst fn GetOrCreate<T>(values: __il::ByRefMut<T>) -> T;
            ctor fn New(p: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn StartTransitionEnum(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: i32, endValue: i32, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool;
            inst fn StartTransition_BackgroundPosition_BackgroundPosition14(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::UIElements::BackgroundPosition, endValue: crate::UnityEngine::UIElements::BackgroundPosition, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_BackgroundRepeat_BackgroundRepeat15(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::UIElements::BackgroundRepeat, endValue: crate::UnityEngine::UIElements::BackgroundRepeat, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_BackgroundSize_BackgroundSize16(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::UIElements::BackgroundSize, endValue: crate::UnityEngine::UIElements::BackgroundSize, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_Background_Background5(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::UIElements::Background, endValue: crate::UnityEngine::UIElements::Background, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_Color_Color4(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::Color, endValue: crate::UnityEngine::Color, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_FontDefinition_FontDefinition6(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::UIElements::FontDefinition, endValue: crate::UnityEngine::UIElements::FontDefinition, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_Font_Font7(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: __il::Gc<crate::UnityEngine::Font>, endValue: __il::Gc<crate::UnityEngine::Font>, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_Length_Length3(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::UIElements::Length, endValue: crate::UnityEngine::UIElements::Length, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_List_1_List_1_17(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, endValue: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_MaterialDefinition_MaterialDefinition18(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::UIElements::MaterialDefinition, endValue: crate::UnityEngine::UIElements::MaterialDefinition, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_Ratio_Ratio12(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::UIElements::Ratio, endValue: crate::UnityEngine::UIElements::Ratio, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_Rotate_Rotate10(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::UIElements::Rotate, endValue: crate::UnityEngine::UIElements::Rotate, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_Scale_Scale9(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::UIElements::Scale, endValue: crate::UnityEngine::UIElements::Scale, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_T_T_StylePropertyAnimationSystem_Values_1_0<T>(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: T, endValue: T, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>, values: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<T>>) -> bool = "StartTransition";
            inst fn StartTransition_TextShadow_TextShadow8(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::UIElements::TextShadow, endValue: crate::UnityEngine::UIElements::TextShadow, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_TransformOrigin_TransformOrigin13(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::UIElements::TransformOrigin, endValue: crate::UnityEngine::UIElements::TransformOrigin, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_Translate_Translate11(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: crate::UnityEngine::UIElements::Translate, endValue: crate::UnityEngine::UIElements::Translate, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_f32_f32_1(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: f32, endValue: f32, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn StartTransition_i32_i32_2(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: i32, endValue: i32, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "StartTransition";
            inst fn Update(updateTime: f64);
            inst fn UpdateAnimation(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId);
            inst fn UpdateTracking<T>(values: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<T>>);
            inst fn _ctor(p: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+AnimationDataSet_2"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/AnimationDataSet`2", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+AnimationDataSet_2")]
    struct StylePropertyAnimationSystem_AnimationDataSet_2<TTimingData, TStyleData> {
        fields {
            pub elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub properties: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleSheets::StylePropertyId>>,
            pub timing: __il::Gc<__il::Il2CppArray<TTimingData>>,
            pub style: __il::Gc<__il::Il2CppArray<TStyleData>>,
            pub count: i32,
            pub indices: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ElementPropertyPair, i32>>,
        }
        methods {
            inst fn Add(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, timingData: TTimingData, styleData: TStyleData);
            static fn Create() -> crate::UnityEngine::UIElements::StylePropertyAnimationSystem_AnimationDataSet_2<TTimingData, TStyleData>;
            inst fn GetActivePropertiesForElement(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, outProperties: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StylePropertyId>>);
            inst fn IndexOf(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, index: __il::ByRefMut<i32>) -> bool;
            inst fn LocalInit();
            inst fn Remove(cancelledIndex: i32);
            inst fn RemoveAll_1() = "RemoveAll";
            inst fn RemoveAll_VisualElement0(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = "RemoveAll";
            inst fn Replace(index: i32, timingData: TTimingData, styleData: TStyleData);
            inst fn get_capacity() -> i32;
            inst fn set_capacity(value: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ElementPropertyPair"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ElementPropertyPair", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ElementPropertyPair")]
    struct StylePropertyAnimationSystem_ElementPropertyPair {
        fields {
            pub element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub property: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ElementPropertyPair+EqualityComparer")]
            pub EqualityComparer = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ElementPropertyPair_EqualityComparer;
        }
        methods {
            inst fn _ctor(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, property: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ElementPropertyPair+EqualityComparer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ElementPropertyPair/EqualityComparer", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ElementPropertyPair+EqualityComparer")]
    class StylePropertyAnimationSystem_ElementPropertyPair_EqualityComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ElementPropertyPair>,
        }
        methods {
            inst fn Equals(x: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ElementPropertyPair, y: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ElementPropertyPair) -> bool;
            inst fn GetHashCode(obj: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ElementPropertyPair) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+TransitionState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/TransitionState")]
    enum StylePropertyAnimationSystem_TransitionState: i32 {
        Canceled = 8i32,
        Ended = 4i32,
        None = 0i32,
        Running = 1i32,
        Started = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+Values")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/Values", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+Values")]
    class StylePropertyAnimationSystem_Values: __il::Il2CppObject, contract = StylePropertyAnimationSystem_Values_Methods {
        methods {
            abstract(4) fn CancelAllAnimations_0() = "CancelAllAnimations";
            abstract(5) fn CancelAllAnimations_VisualElement1(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = "CancelAllAnimations";
            abstract(6) fn CancelAnimation(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId);
            abstract(8) fn GetAllAnimations(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, outPropertyIds: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StylePropertyId>>);
            ctor fn New();
            abstract(9) fn Update(currentTime: f64);
            abstract(7) fn UpdateAnimation(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId);
            abstract(11) fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            abstract(12) fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            abstract(10) fn UpdateValues();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesBackground")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesBackground", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesBackground")]
    class StylePropertyAnimationSystem_ValuesBackground: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesDiscrete_1<crate::UnityEngine::UIElements::Background> {
        methods {
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesBackgroundPosition"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesBackgroundPosition", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesBackgroundPosition")]
    class StylePropertyAnimationSystem_ValuesBackgroundPosition: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesDiscrete_1<crate::UnityEngine::UIElements::BackgroundPosition> {
        methods {
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesBackgroundRepeat"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesBackgroundRepeat", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesBackgroundRepeat")]
    class StylePropertyAnimationSystem_ValuesBackgroundRepeat: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesDiscrete_1<crate::UnityEngine::UIElements::BackgroundRepeat> {
        methods {
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesBackgroundSize"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesBackgroundSize", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesBackgroundSize")]
    class StylePropertyAnimationSystem_ValuesBackgroundSize: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<crate::UnityEngine::UIElements::BackgroundSize> {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::BackgroundSize, crate::UnityEngine::UIElements::BackgroundSize, bool>>,
        }
        methods {
            inst fn ConvertUnits(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, a: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundSize>, b: __il::ByRefMut<crate::UnityEngine::UIElements::BackgroundSize>) -> bool;
            static fn IsSame(a: crate::UnityEngine::UIElements::BackgroundSize, b: crate::UnityEngine::UIElements::BackgroundSize) -> bool;
            static fn Lerp(a: crate::UnityEngine::UIElements::BackgroundSize, b: crate::UnityEngine::UIElements::BackgroundSize, t: f32) -> crate::UnityEngine::UIElements::BackgroundSize;
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::BackgroundSize, crate::UnityEngine::UIElements::BackgroundSize, bool>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesColor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesColor", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesColor")]
    class StylePropertyAnimationSystem_ValuesColor: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<crate::UnityEngine::Color> {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<crate::UnityEngine::Color, crate::UnityEngine::Color, bool>>,
        }
        methods {
            static fn IsSame(c: crate::UnityEngine::Color, d: crate::UnityEngine::Color) -> bool;
            static fn Lerp(a: crate::UnityEngine::Color, b: crate::UnityEngine::Color, t: f32) -> crate::UnityEngine::Color;
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<crate::UnityEngine::Color, crate::UnityEngine::Color, bool>>;
        }
    }
}
// The parent, `crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<T>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesDiscrete_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesDiscrete`1", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesDiscrete_1")]
    class StylePropertyAnimationSystem_ValuesDiscrete_1<T>: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<T>, parent_fields = 0x10 {
        __cordl_parent_m_CurrentTime: f64,
        __cordl_parent_m_CurrentFrameEventsState: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_TransitionEventsFrameState<T>>,
        __cordl_parent_m_NextFrameEventsState: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_TransitionEventsFrameState<T>>,
        __cordl_parent_running: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_AnimationDataSet_2<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_TimingData<T>, crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_StyleData<T>>,
        __cordl_parent_completed: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_AnimationDataSet_2<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_EmptyData<T>, T>,
    }, contract = StylePropertyAnimationSystem_ValuesDiscrete_1_Methods {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<T, T, bool>>,
        }
        methods {
            static fn IsSame(a: T, b: T) -> bool;
            static fn Lerp(a: T, b: T, t: f32) -> T;
            ctor fn New();
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<T, T, bool>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesEnum")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesEnum", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesEnum")]
    class StylePropertyAnimationSystem_ValuesEnum: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesDiscrete_1<i32> {
        methods {
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesFloat")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesFloat", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesFloat")]
    class StylePropertyAnimationSystem_ValuesFloat: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<f32> {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<f32, f32, bool>>,
        }
        methods {
            static fn IsSame(a: f32, b: f32) -> bool;
            static fn Lerp(a: f32, b: f32, result: __il::ByRefMut<f32>, t: f32);
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<f32, f32, bool>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesFont")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesFont", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesFont")]
    class StylePropertyAnimationSystem_ValuesFont: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesDiscrete_1<__il::Gc<crate::UnityEngine::Font>> {
        methods {
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesFontDefinition"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesFontDefinition", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesFontDefinition")]
    class StylePropertyAnimationSystem_ValuesFontDefinition: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ValuesDiscrete_1<crate::UnityEngine::UIElements::FontDefinition> {
        methods {
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesInt")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesInt", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesInt")]
    class StylePropertyAnimationSystem_ValuesInt: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<i32> {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<i32, i32, bool>>,
        }
        methods {
            static fn IsSame(a: i32, b: i32) -> bool;
            static fn Lerp(a: i32, b: i32, t: f32) -> i32;
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<i32, i32, bool>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesLength")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesLength", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesLength")]
    class StylePropertyAnimationSystem_ValuesLength: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<crate::UnityEngine::UIElements::Length> {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::Length, crate::UnityEngine::UIElements::Length, bool>>,
        }
        methods {
            inst fn ConvertUnits(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, a: __il::ByRefMut<crate::UnityEngine::UIElements::Length>, b: __il::ByRefMut<crate::UnityEngine::UIElements::Length>) -> bool;
            static fn IsSame(a: crate::UnityEngine::UIElements::Length, b: crate::UnityEngine::UIElements::Length) -> bool;
            static fn Lerp(a: crate::UnityEngine::UIElements::Length, b: crate::UnityEngine::UIElements::Length, t: f32) -> crate::UnityEngine::UIElements::Length;
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::Length, crate::UnityEngine::UIElements::Length, bool>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesListFilterFunction"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesListFilterFunction", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesListFilterFunction")]
    class StylePropertyAnimationSystem_ValuesListFilterFunction: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>> {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, bool>>,
        }
        methods {
            static fn AreFilterDefinitionsCompatible(filterDef1: __il::Gc<crate::UnityEngine::UIElements::FilterFunctionDefinition>, filterDef2: __il::Gc<crate::UnityEngine::UIElements::FilterFunctionDefinition>) -> bool;
            inst fn ConvertUnits(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, a: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>>, b: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>>) -> bool;
            virtual(15) fn Copy(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>;
            static fn GetFunctionOrDefault(srcList: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>>, refList: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>>, index: i32) -> crate::UnityEngine::UIElements::FilterFunction;
            static fn IsSame(a: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, b: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>) -> bool;
            static fn Lerp(a: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, b: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>>, t: f32);
            static fn LerpFilterParameters(a: crate::UnityEngine::UIElements::FilterParameter, b: crate::UnityEngine::UIElements::FilterParameter, t: f32) -> crate::UnityEngine::UIElements::FilterParameter;
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, bool>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesMaterialDefinition"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesMaterialDefinition", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesMaterialDefinition")]
    class StylePropertyAnimationSystem_ValuesMaterialDefinition: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<crate::UnityEngine::UIElements::MaterialDefinition> {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::MaterialDefinition, crate::UnityEngine::UIElements::MaterialDefinition, bool>>,
        }
        methods {
            inst fn ConvertUnits(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, a: __il::ByRefMut<crate::UnityEngine::UIElements::MaterialDefinition>, b: __il::ByRefMut<crate::UnityEngine::UIElements::MaterialDefinition>) -> bool;
            virtual(15) fn Copy(value: crate::UnityEngine::UIElements::MaterialDefinition) -> crate::UnityEngine::UIElements::MaterialDefinition;
            static fn GetValueOrDefault(srcList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::MaterialPropertyValue>>, refList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::MaterialPropertyValue>>, index: i32) -> crate::UnityEngine::UIElements::MaterialPropertyValue;
            static fn IsSame(a: crate::UnityEngine::UIElements::MaterialDefinition, b: crate::UnityEngine::UIElements::MaterialDefinition) -> bool;
            static fn Lerp(a: crate::UnityEngine::UIElements::MaterialDefinition, b: crate::UnityEngine::UIElements::MaterialDefinition, result: __il::ByRefMut<crate::UnityEngine::UIElements::MaterialDefinition>, t: f32);
            static fn LerpPropertyValues(a: crate::UnityEngine::UIElements::MaterialPropertyValue, b: crate::UnityEngine::UIElements::MaterialPropertyValue, t: f32) -> crate::UnityEngine::UIElements::MaterialPropertyValue;
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::MaterialDefinition, crate::UnityEngine::UIElements::MaterialDefinition, bool>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesRatio")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesRatio", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesRatio")]
    class StylePropertyAnimationSystem_ValuesRatio: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<crate::UnityEngine::UIElements::Ratio> {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::Ratio, crate::UnityEngine::UIElements::Ratio, bool>>,
        }
        methods {
            inst fn ConvertUnits(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, a: __il::ByRefMut<crate::UnityEngine::UIElements::Ratio>, b: __il::ByRefMut<crate::UnityEngine::UIElements::Ratio>) -> bool;
            static fn IsSame(a: crate::UnityEngine::UIElements::Ratio, b: crate::UnityEngine::UIElements::Ratio) -> bool;
            static fn Lerp(a: crate::UnityEngine::UIElements::Ratio, b: crate::UnityEngine::UIElements::Ratio, t: f32) -> crate::UnityEngine::UIElements::Ratio;
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::Ratio, crate::UnityEngine::UIElements::Ratio, bool>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesRotate")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesRotate", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesRotate")]
    class StylePropertyAnimationSystem_ValuesRotate: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<crate::UnityEngine::UIElements::Rotate> {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::Rotate, crate::UnityEngine::UIElements::Rotate, bool>>,
        }
        methods {
            static fn IsSame(a: crate::UnityEngine::UIElements::Rotate, b: crate::UnityEngine::UIElements::Rotate) -> bool;
            static fn Lerp(a: crate::UnityEngine::UIElements::Rotate, b: crate::UnityEngine::UIElements::Rotate, t: f32) -> crate::UnityEngine::UIElements::Rotate;
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::Rotate, crate::UnityEngine::UIElements::Rotate, bool>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesScale")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesScale", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesScale")]
    class StylePropertyAnimationSystem_ValuesScale: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<crate::UnityEngine::UIElements::Scale> {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::Scale, crate::UnityEngine::UIElements::Scale, bool>>,
        }
        methods {
            static fn IsSame(a: crate::UnityEngine::UIElements::Scale, b: crate::UnityEngine::UIElements::Scale) -> bool;
            static fn Lerp(a: crate::UnityEngine::UIElements::Scale, b: crate::UnityEngine::UIElements::Scale, t: f32) -> crate::UnityEngine::UIElements::Scale;
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::Scale, crate::UnityEngine::UIElements::Scale, bool>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesTextShadow")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesTextShadow", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesTextShadow")]
    class StylePropertyAnimationSystem_ValuesTextShadow: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<crate::UnityEngine::UIElements::TextShadow> {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::TextShadow, crate::UnityEngine::UIElements::TextShadow, bool>>,
        }
        methods {
            static fn IsSame(a: crate::UnityEngine::UIElements::TextShadow, b: crate::UnityEngine::UIElements::TextShadow) -> bool;
            static fn Lerp(a: crate::UnityEngine::UIElements::TextShadow, b: crate::UnityEngine::UIElements::TextShadow, t: f32) -> crate::UnityEngine::UIElements::TextShadow;
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::TextShadow, crate::UnityEngine::UIElements::TextShadow, bool>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesTransformOrigin"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesTransformOrigin", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesTransformOrigin")]
    class StylePropertyAnimationSystem_ValuesTransformOrigin: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<crate::UnityEngine::UIElements::TransformOrigin> {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::TransformOrigin, crate::UnityEngine::UIElements::TransformOrigin, bool>>,
        }
        methods {
            inst fn ConvertUnits(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, a: __il::ByRefMut<crate::UnityEngine::UIElements::TransformOrigin>, b: __il::ByRefMut<crate::UnityEngine::UIElements::TransformOrigin>) -> bool;
            static fn IsSame(a: crate::UnityEngine::UIElements::TransformOrigin, b: crate::UnityEngine::UIElements::TransformOrigin) -> bool;
            static fn Lerp(a: crate::UnityEngine::UIElements::TransformOrigin, b: crate::UnityEngine::UIElements::TransformOrigin, t: f32) -> crate::UnityEngine::UIElements::TransformOrigin;
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::TransformOrigin, crate::UnityEngine::UIElements::TransformOrigin, bool>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesTranslate")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/ValuesTranslate", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+ValuesTranslate")]
    class StylePropertyAnimationSystem_ValuesTranslate: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1<crate::UnityEngine::UIElements::Translate> {
        fields {
            pub _SameFunc_k__BackingField: __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::Translate, crate::UnityEngine::UIElements::Translate, bool>>,
        }
        methods {
            inst fn ConvertUnits(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, a: __il::ByRefMut<crate::UnityEngine::UIElements::Translate>, b: __il::ByRefMut<crate::UnityEngine::UIElements::Translate>) -> bool;
            static fn IsSame(a: crate::UnityEngine::UIElements::Translate, b: crate::UnityEngine::UIElements::Translate) -> bool;
            static fn Lerp(a: crate::UnityEngine::UIElements::Translate, b: crate::UnityEngine::UIElements::Translate, t: f32) -> crate::UnityEngine::UIElements::Translate;
            ctor fn New();
            inst fn UpdateComputedStyle_0() = "UpdateComputedStyle";
            inst fn UpdateComputedStyle_i32_1(i: i32) = "UpdateComputedStyle";
            inst fn UpdateValues();
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<crate::UnityEngine::UIElements::Translate, crate::UnityEngine::UIElements::Translate, bool>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/Values`1", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1")]
    class StylePropertyAnimationSystem_Values_1<T>: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values, contract = StylePropertyAnimationSystem_Values_1_Methods {
        fields {
            pub m_CurrentTime: f64,
            pub m_CurrentFrameEventsState: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_TransitionEventsFrameState<T>>,
            pub m_NextFrameEventsState: __il::Gc<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_TransitionEventsFrameState<T>>,
            pub running: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_AnimationDataSet_2<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_TimingData<T>, crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_StyleData<T>>,
            pub completed: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_AnimationDataSet_2<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_EmptyData<T>, T>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1+EmptyData")]
            pub EmptyData = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_EmptyData<T>;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1+StyleData")]
            pub StyleData = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_StyleData<T>;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1+TimingData")]
            pub TimingData = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_TimingData<T>;
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1+TransitionEventsFrameState")]
            pub TransitionEventsFrameState = crate::UnityEngine::UIElements::StylePropertyAnimationSystem_Values_1_TransitionEventsFrameState<T>;
        }
        methods {
            inst fn CancelAllAnimations_0() = "CancelAllAnimations";
            inst fn CancelAllAnimations_VisualElement1(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = "CancelAllAnimations";
            inst fn CancelAnimation(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId);
            inst fn ClearEventQueue(epp: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ElementPropertyPair);
            inst fn ComputeReversingDelay(delay: f32, newReversingShorteningFactor: f32) -> f32;
            inst fn ComputeReversingDuration(newTransitionDuration: f32, newReversingShorteningFactor: f32) -> f32;
            inst fn ComputeReversingShorteningFactor(oldIndex: i32) -> f32;
            virtual(14) fn ConvertUnits(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, a: __il::ByRefMut<T>, b: __il::ByRefMut<T>) -> bool;
            virtual(15) fn Copy(value: T) -> T;
            inst fn ForceComputedStyleEndValue(runningIndex: i32);
            inst fn GetAllAnimations(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, outPropertyIds: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StylePropertyId>>);
            ctor fn New();
            inst fn ProcessEventQueue();
            inst fn QueueEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, epp: crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ElementPropertyPair);
            inst fn QueueTransitionCancelEvent(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, runningIndex: i32, panelElapsed: f64);
            inst fn QueueTransitionEndEvent(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, runningIndex: i32);
            inst fn QueueTransitionRunEvent(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, runningIndex: i32);
            inst fn QueueTransitionStartEvent(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, runningIndex: i32);
            inst fn SendTransitionCancelEvent(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, runningIndex: i32, panelElapsed: f64);
            inst fn StartTransition(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prop: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, startValue: T, endValue: T, duration: f32, delay: f32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>, currentTime: f64) -> bool;
            inst fn SwapFrameStates();
            inst fn Update(currentTime: f64);
            inst fn UpdateAnimation(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId);
            inst fn UpdateProgress(currentTime: f64);
            inst fn _ctor() = ".ctor";
            abstract(13) fn get_SameFunc() -> __il::Gc<crate::System::Func_3<T, T, bool>>;
            inst fn get_isEmpty() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1+EmptyData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/Values`1/EmptyData", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1+EmptyData")]
    struct StylePropertyAnimationSystem_Values_1_EmptyData<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1+StyleData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/Values`1/StyleData", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1+StyleData")]
    struct StylePropertyAnimationSystem_Values_1_StyleData<T> {
        fields {
            pub startValue: T,
            pub endValue: T,
            pub reversingAdjustedStartValue: T,
            pub currentValue: T,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1+TimingData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/Values`1/TimingData", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1+TimingData")]
    struct StylePropertyAnimationSystem_Values_1_TimingData<T> {
        fields {
            pub startTime: f64,
            pub duration: f32,
            pub easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>,
            pub easedProgress: f32,
            pub reversingShorteningFactor: f32,
            pub isStarted: bool,
            pub delay: f32,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1+TransitionEventsFrameState"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyAnimationSystem/Values`1/TransitionEventsFrameState", feature = "UnityEngine+UIElements+StylePropertyAnimationSystem+Values_1+TransitionEventsFrameState")]
    class StylePropertyAnimationSystem_Values_1_TransitionEventsFrameState<T>: __il::Il2CppObject {
        fields {
            pub elementPropertyStateDelta: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ElementPropertyPair, crate::UnityEngine::UIElements::StylePropertyAnimationSystem_TransitionState>>,
            pub elementPropertyQueuedEvents: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::UIElements::StylePropertyAnimationSystem_ElementPropertyPair, __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::UnityEngine::UIElements::EventBase>>>>>,
            pub panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>,
            pub m_ChangesCount: i32,
        }
        methods {
            inst fn Clear();
            static fn GetPooledQueue() -> __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::UnityEngine::UIElements::EventBase>>>;
            ctor fn New();
            inst fn RegisterChange();
            inst fn StateChanged() -> bool;
            inst fn UnregisterChange();
            inst fn _ctor() = ".ctor";
        }
    }
}
