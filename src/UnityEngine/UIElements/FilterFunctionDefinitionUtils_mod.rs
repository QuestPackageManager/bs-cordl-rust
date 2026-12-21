use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FilterFunctionDefinitionUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FilterFunctionDefinitionUtils", feature = "UnityEngine+UIElements+FilterFunctionDefinitionUtils")]
    class FilterFunctionDefinitionUtils: __il::Il2CppObject {
        methods {
            static fn ApplyBlurSettings(mpb: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, context: crate::UnityEngine::UIElements::FilterPassContext);
            static fn ApplySettings(mpb: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, context: crate::UnityEngine::UIElements::FilterPassContext);
            static fn ComputeHorizontalBlurMargins(func: crate::UnityEngine::UIElements::FilterFunction) -> crate::UnityEngine::UIElements::PostProcessingMargins;
            static fn ComputeVerticalBlurMargins(func: crate::UnityEngine::UIElements::FilterFunction) -> crate::UnityEngine::UIElements::PostProcessingMargins;
            static fn CreateBlurFilterFunctionDefinition() -> __il::Gc<crate::UnityEngine::UIElements::FilterFunctionDefinition>;
            static fn CreateColorEffectFilterFunctionDefinition(filterType: crate::UnityEngine::UIElements::FilterFunctionType) -> __il::Gc<crate::UnityEngine::UIElements::FilterFunctionDefinition>;
            static fn GetBuiltinDefinition(_cordl_type: crate::UnityEngine::UIElements::FilterFunctionType) -> __il::Gc<crate::UnityEngine::UIElements::FilterFunctionDefinition>;
            static fn GetBuiltinFilterName(_cordl_type: crate::UnityEngine::UIElements::FilterFunctionType) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
