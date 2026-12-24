use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IStylePropertyAnimations")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IStylePropertyAnimations", feature = "UnityEngine+UIElements+IStylePropertyAnimations")]
    interface IStylePropertyAnimations, contract = IStylePropertyAnimations_Methods {
        methods {
            virtual(22) fn CancelAllAnimations();
            virtual(21) fn CancelAnimation(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId);
            virtual(20) fn GetAllAnimations(outPropertyIds: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StylePropertyId>>);
            virtual(4) fn StartEnum(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: i32, to: i32, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool;
            virtual(14) fn Start_BackgroundPosition_BackgroundPosition13(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::BackgroundPosition, to: crate::UnityEngine::UIElements::BackgroundPosition, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(15) fn Start_BackgroundRepeat_BackgroundRepeat14(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::BackgroundRepeat, to: crate::UnityEngine::UIElements::BackgroundRepeat, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(16) fn Start_BackgroundSize_BackgroundSize15(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::BackgroundSize, to: crate::UnityEngine::UIElements::BackgroundSize, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(5) fn Start_Background_Background4(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::Background, to: crate::UnityEngine::UIElements::Background, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(3) fn Start_Color_Color3(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::Color, to: crate::UnityEngine::Color, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(6) fn Start_FontDefinition_FontDefinition5(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::FontDefinition, to: crate::UnityEngine::UIElements::FontDefinition, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(7) fn Start_Font_Font6(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: __il::Gc<crate::UnityEngine::Font>, to: __il::Gc<crate::UnityEngine::Font>, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(2) fn Start_Length_Length2(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::Length, to: crate::UnityEngine::UIElements::Length, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(17) fn Start_List_1_List_1_16(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, to: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(18) fn Start_MaterialDefinition_MaterialDefinition17(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::MaterialDefinition, to: crate::UnityEngine::UIElements::MaterialDefinition, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(12) fn Start_Ratio_Ratio11(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::Ratio, to: crate::UnityEngine::UIElements::Ratio, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(11) fn Start_Rotate_Rotate10(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::Rotate, to: crate::UnityEngine::UIElements::Rotate, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(9) fn Start_Scale_Scale8(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::Scale, to: crate::UnityEngine::UIElements::Scale, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(8) fn Start_TextShadow_TextShadow7(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::TextShadow, to: crate::UnityEngine::UIElements::TextShadow, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(13) fn Start_TransformOrigin_TransformOrigin12(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::TransformOrigin, to: crate::UnityEngine::UIElements::TransformOrigin, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(10) fn Start_Translate_Translate9(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: crate::UnityEngine::UIElements::Translate, to: crate::UnityEngine::UIElements::Translate, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(0) fn Start_f32_f32_0(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: f32, to: f32, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(1) fn Start_i32_i32_1(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, from: i32, to: i32, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool = "Start";
            virtual(19) fn UpdateAnimation(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId);
            virtual(25) fn get_completedAnimationCount() -> i32;
            virtual(23) fn get_runningAnimationCount() -> i32;
            virtual(26) fn set_completedAnimationCount(value: i32);
            virtual(24) fn set_runningAnimationCount(value: i32);
        }
    }
}
