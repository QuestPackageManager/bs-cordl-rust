use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindingContext")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindingContext", feature = "UnityEngine+UIElements+BindingContext")]
    struct BindingContext {
        fields {
            pub m_TargetElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_BindingId: crate::UnityEngine::UIElements::BindingId,
            pub m_DataSourcePath: crate::Unity::Properties::PropertyPath,
            pub m_DataSource: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor(targetElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bindingId: __il::ByRef<crate::UnityEngine::UIElements::BindingId>, resolvedDataSourcePath: __il::ByRef<crate::Unity::Properties::PropertyPath>, resolvedDataSource: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_bindingId() -> crate::UnityEngine::UIElements::BindingId;
            inst fn get_dataSource() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_dataSourcePath() -> crate::Unity::Properties::PropertyPath;
            inst fn get_targetElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
        }
    }
}
