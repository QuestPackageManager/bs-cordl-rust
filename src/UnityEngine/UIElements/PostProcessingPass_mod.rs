use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PostProcessingPass")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PostProcessingPass", feature = "UnityEngine+UIElements+PostProcessingPass")]
    struct PostProcessingPass {
        fields {
            pub m_Material: __il::Gc<crate::UnityEngine::Material>,
            pub m_PassIndex: i32,
            pub m_ParameterBindings: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::ParameterBinding>>,
            pub m_ReadMargins: crate::UnityEngine::UIElements::PostProcessingMargins,
            pub m_WriteMargins: crate::UnityEngine::UIElements::PostProcessingMargins,
            pub _prepareMaterialPropertyBlockCallback_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::PostProcessingPass_PrepareMaterialPropertyBlockDelegate>,
            pub _applySettingsCallback_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::PostProcessingPass_ApplyFilterPassSettingsDelegate>,
            pub _computeRequiredReadMarginsCallback_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::PostProcessingPass_ComputeRequiredMarginsDelegate>,
            pub _computeRequiredWriteMarginsCallback_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::PostProcessingPass_ComputeRequiredMarginsDelegate>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+PostProcessingPass+ApplyFilterPassSettingsDelegate")]
            pub ApplyFilterPassSettingsDelegate = crate::UnityEngine::UIElements::PostProcessingPass_ApplyFilterPassSettingsDelegate;
            #[cfg(feature = "UnityEngine+UIElements+PostProcessingPass+ComputeRequiredMarginsDelegate")]
            pub ComputeRequiredMarginsDelegate = crate::UnityEngine::UIElements::PostProcessingPass_ComputeRequiredMarginsDelegate;
            #[cfg(feature = "UnityEngine+UIElements+PostProcessingPass+PrepareMaterialPropertyBlockDelegate")]
            pub PrepareMaterialPropertyBlockDelegate = crate::UnityEngine::UIElements::PostProcessingPass_PrepareMaterialPropertyBlockDelegate;
        }
        methods {
            inst fn get_applySettingsCallback() -> __il::Gc<crate::UnityEngine::UIElements::PostProcessingPass_ApplyFilterPassSettingsDelegate>;
            inst fn get_computeRequiredReadMarginsCallback() -> __il::Gc<crate::UnityEngine::UIElements::PostProcessingPass_ComputeRequiredMarginsDelegate>;
            inst fn get_computeRequiredWriteMarginsCallback() -> __il::Gc<crate::UnityEngine::UIElements::PostProcessingPass_ComputeRequiredMarginsDelegate>;
            inst fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_parameterBindings() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::ParameterBinding>>;
            inst fn get_passIndex() -> i32;
            inst fn get_readMargins() -> crate::UnityEngine::UIElements::PostProcessingMargins;
            inst fn get_writeMargins() -> crate::UnityEngine::UIElements::PostProcessingMargins;
            inst fn set_applySettingsCallback(value: __il::Gc<crate::UnityEngine::UIElements::PostProcessingPass_ApplyFilterPassSettingsDelegate>);
            inst fn set_computeRequiredReadMarginsCallback(value: __il::Gc<crate::UnityEngine::UIElements::PostProcessingPass_ComputeRequiredMarginsDelegate>);
            inst fn set_computeRequiredWriteMarginsCallback(value: __il::Gc<crate::UnityEngine::UIElements::PostProcessingPass_ComputeRequiredMarginsDelegate>);
            inst fn set_material(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_parameterBindings(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::ParameterBinding>>);
            inst fn set_passIndex(value: i32);
            inst fn set_readMargins(value: crate::UnityEngine::UIElements::PostProcessingMargins);
            inst fn set_writeMargins(value: crate::UnityEngine::UIElements::PostProcessingMargins);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+PostProcessingPass+ApplyFilterPassSettingsDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PostProcessingPass/ApplyFilterPassSettingsDelegate", feature = "UnityEngine+UIElements+PostProcessingPass+ApplyFilterPassSettingsDelegate")]
    class PostProcessingPass_ApplyFilterPassSettingsDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(mpb: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, context: crate::UnityEngine::UIElements::FilterPassContext);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+PostProcessingPass+ComputeRequiredMarginsDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PostProcessingPass/ComputeRequiredMarginsDelegate", feature = "UnityEngine+UIElements+PostProcessingPass+ComputeRequiredMarginsDelegate")]
    class PostProcessingPass_ComputeRequiredMarginsDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(func: crate::UnityEngine::UIElements::FilterFunction) -> crate::UnityEngine::UIElements::PostProcessingMargins;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+PostProcessingPass+PrepareMaterialPropertyBlockDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PostProcessingPass/PrepareMaterialPropertyBlockDelegate", feature = "UnityEngine+UIElements+PostProcessingPass+PrepareMaterialPropertyBlockDelegate")]
    class PostProcessingPass_PrepareMaterialPropertyBlockDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(mpb: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, func: crate::UnityEngine::UIElements::FilterFunction);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
