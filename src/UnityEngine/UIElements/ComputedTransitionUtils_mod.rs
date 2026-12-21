use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ComputedTransitionUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ComputedTransitionUtils", feature = "UnityEngine+UIElements+ComputedTransitionUtils")]
    class ComputedTransitionUtils: __il::Il2CppObject {
        methods {
            static fn ComputeTransitionPropertyData(computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, outData: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::ComputedTransitionProperty>>);
            static fn ConvertTransitionFunction(mode: crate::UnityEngine::UIElements::EasingMode) -> __il::Gc<crate::System::Func_2<f32, f32>>;
            static fn ConvertTransitionTime(_cordl_time: crate::UnityEngine::UIElements::TimeValue) -> i32;
            static fn GetOrComputeTransitionPropertyData(computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::ComputedTransitionProperty>>;
            static fn GetTransitionHashCode(cs: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>) -> i32;
            static fn GetTransitionProperty(computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, result: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedTransitionProperty>) -> bool;
            static fn GetWrappingTransitionData<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, i: i32, defaultValue: T) -> T;
            static fn HasTransitionProperty(computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> bool;
            static fn SameTransitionProperty_ByRefMut_ByRefMut0(x: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, y: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>) -> bool = "SameTransitionProperty";
            static fn SameTransitionProperty_List_1_List_1_1(a: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StylePropertyName>>, b: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StylePropertyName>>) -> bool = "SameTransitionProperty";
            static fn SameTransitionProperty_List_1_List_1_2(a: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TimeValue>>, b: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TimeValue>>) -> bool = "SameTransitionProperty";
            static fn UpdateComputedTransitions(computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>);
        }
    }
}
