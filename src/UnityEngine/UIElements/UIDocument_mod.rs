use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIDocument")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIDocument", feature = "UnityEngine+UIElements+UIDocument")]
    class UIDocument: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_UIDocumentCreationIndex: i32,
            pub m_PanelSettings: __il::Gc<crate::UnityEngine::UIElements::PanelSettings>,
            pub m_PreviousPanelSettings: __il::Gc<crate::UnityEngine::UIElements::PanelSettings>,
            pub m_ParentUI: __il::Gc<crate::UnityEngine::UIElements::UIDocument>,
            pub m_ChildrenContent: __il::Gc<crate::UnityEngine::UIElements::UIDocumentList>,
            pub m_ChildrenContentCopy: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIDocument>>>,
            pub sourceAsset: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>,
            pub m_RootVisualElement: __il::Gc<crate::UnityEngine::UIElements::UIDocumentRootElement>,
            pub _focusRing_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElementFocusRing>,
            pub softPointerCaptures: i32,
            pub m_FirstChildInsertIndex: i32,
            pub m_SortingOrder: f32,
            pub m_Position: crate::UnityEngine::UIElements::Position,
            pub m_WorldSpaceSizeMode: crate::UnityEngine::UIElements::UIDocument_WorldSpaceSizeMode,
            pub m_WorldSpaceWidth: f32,
            pub m_WorldSpaceHeight: f32,
            pub m_PivotReferenceSize: crate::UnityEngine::UIElements::PivotReferenceSize,
            pub m_Pivot: crate::UnityEngine::UIElements::Pivot,
            pub m_WorldSpaceCollider: __il::Gc<crate::UnityEngine::BoxCollider>,
            pub m_RootHasWorldTransform: bool,
        }
        consts {
            k_DefaultSortingOrder: i32 = 0i32;
            k_EditorElementsWarningMessage: &'static str = "The VisualTreeAsset contains editor-only elements that are incompatible at runtime.\\nTo fix this, remove the editor elements from the VisualTreeAsset.";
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
            inst fn DoUpdate();
            static fn FindRootUIDocument(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::UIDocument>;
            inst fn FindUIDocumentParent() -> __il::Gc<crate::UnityEngine::UIElements::UIDocument>;
            static fn GetPivotAsPercent(origin: crate::UnityEngine::UIElements::Pivot) -> crate::UnityEngine::Vector2;
            static fn IsValidBounds(b: __il::ByRef<crate::UnityEngine::Bounds>) -> bool;
            inst fn LateUpdate();
            inst fn LocalBoundsFromPivotSource() -> crate::UnityEngine::Bounds;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnTransformChildrenChanged();
            inst fn OnTransformParentChanged();
            inst fn PivotOffset() -> crate::UnityEngine::Vector2;
            inst fn ReactToHierarchyChanged();
            inst fn RecreateUI();
            inst fn RemoveChild(child: __il::Gc<crate::UnityEngine::UIElements::UIDocument>);
            inst fn RemoveFromHierarchy();
            inst fn RemoveWorldSpaceCollider();
            inst fn Reset();
            inst fn SanitizeRendererBounds(b: crate::UnityEngine::Bounds) -> crate::UnityEngine::Bounds;
            inst fn ScaleAndFlipMatrix() -> crate::UnityEngine::Matrix4x4;
            inst fn SetTransform();
            inst fn SetupFromHierarchy();
            inst fn SetupPosition();
            inst fn SetupRootClassList();
            inst fn SetupWorldSpaceSize();
            inst fn TransformToGameObjectMatrix() -> crate::UnityEngine::Matrix4x4;
            inst fn UpdateIsWorldSpaceRootFlag();
            inst fn UpdateRenderer();
            inst fn UpdateWorldSpaceCollider(mode: crate::UnityEngine::UIElements::ColliderUpdateMode);
            inst fn _Enable();
            inst fn _ctor() = ".ctor";
            inst fn get_containerPanel() -> __il::Gc<crate::UnityEngine::UIElements::RuntimePanel>;
            inst fn get_firstChildInserIndex() -> i32;
            inst fn get_focusRing() -> __il::Gc<crate::UnityEngine::UIElements::VisualElementFocusRing>;
            inst fn get_isTransformControlledByGameObject() -> bool;
            inst fn get_isWorldSpace() -> bool;
            inst fn get_panelSettings() -> __il::Gc<crate::UnityEngine::UIElements::PanelSettings>;
            inst fn get_parentUI() -> __il::Gc<crate::UnityEngine::UIElements::UIDocument>;
            inst fn get_pivot() -> crate::UnityEngine::UIElements::Pivot;
            inst fn get_pivotReferenceSize() -> crate::UnityEngine::UIElements::PivotReferenceSize;
            inst fn get_pixelsPerUnit() -> f32;
            inst fn get_position() -> crate::UnityEngine::UIElements::Position;
            inst fn get_rootVisualElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_runtimePanel() -> __il::Gc<crate::UnityEngine::UIElements::IRuntimePanel>;
            inst fn get_sortingOrder() -> f32;
            inst fn get_visualTreeAsset() -> __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>;
            inst fn get_worldSpaceSize() -> crate::UnityEngine::Vector2;
            inst fn get_worldSpaceSizeMode() -> crate::UnityEngine::UIElements::UIDocument_WorldSpaceSizeMode;
            inst fn set_focusRing(value: __il::Gc<crate::UnityEngine::UIElements::VisualElementFocusRing>);
            inst fn set_panelSettings(value: __il::Gc<crate::UnityEngine::UIElements::PanelSettings>);
            inst fn set_parentUI(value: __il::Gc<crate::UnityEngine::UIElements::UIDocument>);
            inst fn set_pivot(value: crate::UnityEngine::UIElements::Pivot);
            inst fn set_pivotReferenceSize(value: crate::UnityEngine::UIElements::PivotReferenceSize);
            inst fn set_position(value: crate::UnityEngine::UIElements::Position);
            inst fn set_rootVisualElement(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_sortingOrder(value: f32);
            inst fn set_visualTreeAsset(value: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
            inst fn set_worldSpaceSize(value: crate::UnityEngine::Vector2);
            inst fn set_worldSpaceSizeMode(value: crate::UnityEngine::UIElements::UIDocument_WorldSpaceSizeMode);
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
