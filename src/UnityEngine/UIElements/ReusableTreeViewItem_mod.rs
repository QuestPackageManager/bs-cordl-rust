use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ReusableTreeViewItem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ReusableTreeViewItem", feature = "UnityEngine+UIElements+ReusableTreeViewItem")]
    class ReusableTreeViewItem: crate::UnityEngine::UIElements::ReusableCollectionItem {
        fields {
            pub m_Toggle: __il::Gc<crate::UnityEngine::UIElements::Toggle>,
            pub m_Container: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_IndentElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_BindableContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_Checkmark: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub onPointerUp: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>>>,
            pub onToggleValueChanged: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<bool>>>>,
            pub m_Depth: i32,
            pub m_IndentWidth: f32,
            pub customIndentWidth: crate::System::Nullable_1<f32>,
            pub m_PointerUpCallback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>>>,
            pub m_ToggleValueChangedCallback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<bool>>>>,
            pub m_ToggleGeometryChangedCallback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>>>,
        }
        methods {
            virtual(7) fn DetachElement();
            inst fn Indent(depth: i32);
            virtual(5) fn Init(item: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn InitExpandHierarchy(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, item: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            ctor fn New();
            inst fn OnPointerUp(evt: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn OnToggleGeometryChanged(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnToggleValueChanged(evt: __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<bool>>);
            virtual(6) fn PreAttachElement();
            inst fn SetExpandedWithoutNotify(expanded: bool);
            inst fn SetToggleVisibility(visible: bool);
            inst fn UpdateIndentLayout();
            inst fn _ctor() = ".ctor";
            inst fn add_onPointerUp(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>>>);
            inst fn add_onToggleValueChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<bool>>>>);
            inst fn get_indentWidth() -> f32;
            virtual(4) fn get_rootElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn remove_onPointerUp(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>>>);
            inst fn remove_onToggleValueChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<bool>>>>);
        }
    }
}
