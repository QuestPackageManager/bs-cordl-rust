use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIDocument")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIDocument", feature = "UnityEngine+UIElements+UIDocument")]
    class UIDocument: crate::UnityEngine::MonoBehaviour {
        fields {
            pub m_UIDocumentCreationIndex: i32,
            pub m_PanelSettings: __il::Gc<crate::UnityEngine::UIElements::PanelSettings>,
            pub m_PreviousPanelSettings: __il::Gc<crate::UnityEngine::UIElements::PanelSettings>,
            pub m_ParentUI: __il::Gc<crate::UnityEngine::UIElements::UIDocument>,
            pub m_ChildrenContent: __il::Gc<crate::UnityEngine::UIElements::UIDocumentList>,
            pub m_ChildrenContentCopy: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIDocument>>>,
            pub sourceAsset: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>,
            pub m_RootVisualElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_RuntimePanel: __il::Gc<crate::UnityEngine::UIElements::RuntimePanel>,
            pub m_FirstChildInsertIndex: i32,
            pub m_SortingOrder: f32,
            pub m_WorldSpaceSizeMode: crate::UnityEngine::UIElements::UIDocument_WorldSpaceSizeMode,
            pub m_WorldSpaceWidth: f32,
            pub m_WorldSpaceHeight: f32,
            pub m_RootHasWorldTransform: bool,
        }
        consts {
            k_DefaultSortingOrder: i32 = 0i32;
            k_RootStyleClassName: &'static str = "unity-ui-document__root";
            k_VisualElementNameSuffix: &'static str = "-container";
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIDocument+WorldSpaceSizeMode")]
            pub WorldSpaceSizeMode = crate::UnityEngine::UIElements::UIDocument_WorldSpaceSizeMode;
        }
        methods {
            inst fn AddChildAndInsertContentToVisualTree(child: __il::Gc<crate::UnityEngine::UIElements::UIDocument>);
            inst fn AddOrRemoveRendererComponent();
            inst fn AddRootVisualElementToTree();
            inst fn ApplySortingOrder();
            inst fn Awake();
            inst fn ClearTransform();
            inst fn ComputeTransform(transform: __il::Gc<crate::UnityEngine::Transform>, matrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            inst fn FindUIDocumentParent() -> __il::Gc<crate::UnityEngine::UIElements::UIDocument>;
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnTransformChildrenChanged();
            inst fn OnTransformParentChanged();
            inst fn ReactToHierarchyChanged();
            inst fn RecreateUI();
            inst fn RemoveChild(child: __il::Gc<crate::UnityEngine::UIElements::UIDocument>);
            inst fn RemoveFromHierarchy();
            inst fn Reset();
            inst fn ResolveRuntimePanel();
            inst fn SanitizeRendererBounds(b: crate::UnityEngine::Bounds) -> crate::UnityEngine::Bounds;
            static fn SetNoTransform(visualElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn SetTransform();
            inst fn SetupFromHierarchy();
            inst fn SetupRootClassList();
            inst fn UpdateCutRenderChainFlag();
            inst fn UpdateRenderer();
            inst fn UpdateWorldSpaceSize();
            inst fn _ctor() = ".ctor";
            inst fn get_firstChildInserIndex() -> i32;
            inst fn get_panelSettings() -> __il::Gc<crate::UnityEngine::UIElements::PanelSettings>;
            inst fn get_parentUI() -> __il::Gc<crate::UnityEngine::UIElements::UIDocument>;
            inst fn get_pixelsPerUnit() -> f32;
            inst fn get_rootVisualElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_runtimePanel() -> __il::Gc<crate::UnityEngine::UIElements::IRuntimePanel>;
            inst fn get_sortingOrder() -> f32;
            inst fn get_visualTreeAsset() -> __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>;
            inst fn get_worldSpaceSizeMode() -> crate::UnityEngine::UIElements::UIDocument_WorldSpaceSizeMode;
            inst fn set_panelSettings(value: __il::Gc<crate::UnityEngine::UIElements::PanelSettings>);
            inst fn set_parentUI(value: __il::Gc<crate::UnityEngine::UIElements::UIDocument>);
            inst fn set_sortingOrder(value: f32);
            inst fn set_visualTreeAsset(value: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIDocument+WorldSpaceSizeMode")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIDocument/WorldSpaceSizeMode")]
    enum UIDocument_WorldSpaceSizeMode: i32 {
        Dynamic = 0i32,
        Fixed = 1i32,
    }
}
