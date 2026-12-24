use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FilterFunctionDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FilterFunctionDefinition", feature = "UnityEngine+UIElements+FilterFunctionDefinition")]
    class FilterFunctionDefinition: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_FilterName: __il::Gc<__il::Il2CppString>,
            pub m_Parameters: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::FilterParameterDeclaration>>,
            pub m_Passes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::PostProcessingPass>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_filterName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_parameters() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::FilterParameterDeclaration>>;
            inst fn get_passes() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::PostProcessingPass>>;
            inst fn set_filterName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_parameters(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::FilterParameterDeclaration>>);
            inst fn set_passes(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::PostProcessingPass>>);
        }
    }
}
