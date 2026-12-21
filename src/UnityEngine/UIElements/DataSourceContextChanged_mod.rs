use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DataSourceContextChanged")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DataSourceContextChanged", feature = "UnityEngine+UIElements+DataSourceContextChanged")]
    struct DataSourceContextChanged {
        fields {
            pub m_TargetElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_BindingId: crate::UnityEngine::UIElements::BindingId,
            pub m_PreviousContext: crate::UnityEngine::UIElements::DataSourceContext,
            pub m_NewContext: crate::UnityEngine::UIElements::DataSourceContext,
        }
        methods {
            inst fn _ctor(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingId: __il::ByRef<crate::UnityEngine::UIElements::BindingId>, previousContext: __il::ByRef<crate::UnityEngine::UIElements::DataSourceContext>, newContext: __il::ByRef<crate::UnityEngine::UIElements::DataSourceContext>) = ".ctor";
        }
    }
}
