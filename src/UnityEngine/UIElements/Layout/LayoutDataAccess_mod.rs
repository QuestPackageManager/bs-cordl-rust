use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutDataAccess")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutDataAccess", feature = "UnityEngine+UIElements+Layout+LayoutDataAccess")]
    struct LayoutDataAccess {
        fields {
            pub m_Manager: i32,
            pub m_Nodes: crate::UnityEngine::UIElements::Layout::LayoutDataStore,
            pub m_Configs: crate::UnityEngine::UIElements::Layout::LayoutDataStore,
        }
        methods {
            inst fn GetBaselineFunction(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutBaselineFunction>;
            inst fn GetCacheData(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> crate::UnityEngine::UIElements::Layout::LayoutCacheData as __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutCacheData>;
            inst fn GetComputedData(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> crate::UnityEngine::UIElements::Layout::LayoutComputedData as __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutComputedData>;
            inst fn GetConfigData(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> crate::UnityEngine::UIElements::Layout::LayoutConfigData as __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutConfigData>;
            inst fn GetMeasureFunction(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutMeasureFunction>;
            inst fn GetNodeData(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> crate::UnityEngine::UIElements::Layout::LayoutNodeData as __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutNodeData>;
            inst fn GetOwner(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn GetStyleData(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> crate::UnityEngine::UIElements::Layout::LayoutStyleData as __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutStyleData>;
            inst fn GetTypedConfigDataRef<T>(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle, _cordl_type: crate::UnityEngine::UIElements::Layout::LayoutConfigDataType) -> T as __il::ByRefMut<T>;
            inst fn GetTypedNodeDataRef<T>(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle, _cordl_type: crate::UnityEngine::UIElements::Layout::LayoutNodeDataType) -> T as __il::ByRefMut<T>;
            inst fn SetMeasureFunction(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle, value: __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutMeasureFunction>);
            inst fn SetOwner(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle, value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn _ctor(manager: i32, nodes: crate::UnityEngine::UIElements::Layout::LayoutDataStore, configs: crate::UnityEngine::UIElements::Layout::LayoutDataStore) = ".ctor";
        }
    }
}
