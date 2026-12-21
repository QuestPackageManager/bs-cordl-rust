use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ReusableCollectionItem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ReusableCollectionItem", feature = "UnityEngine+UIElements+ReusableCollectionItem")]
    class ReusableCollectionItem: __il::Il2CppObject {
        fields {
            pub _bindableElement_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _animator_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Experimental::ValueAnimation_1<crate::UnityEngine::UIElements::Experimental::StyleValues>>,
            pub _index_k__BackingField: i32,
            pub _id_k__BackingField: i32,
            pub _isDragGhost_k__BackingField: bool,
            pub onGeometryChanged: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>>>,
            pub m_GeometryChangedEventCallback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>>>,
            pub onDestroy: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>>>,
        }
        methods {
            virtual(8) fn DestroyElement();
            virtual(7) fn DetachElement();
            virtual(5) fn Init(item: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            ctor fn New();
            virtual(11) fn OnGeometryChanged(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            virtual(6) fn PreAttachElement();
            virtual(10) fn SetDragGhost(dragGhost: bool);
            virtual(9) fn SetSelected(selected: bool);
            inst fn _ctor() = ".ctor";
            inst fn add_onDestroy(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>>>);
            inst fn add_onGeometryChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>>>);
            inst fn get_animator() -> __il::Gc<crate::UnityEngine::UIElements::Experimental::ValueAnimation_1<crate::UnityEngine::UIElements::Experimental::StyleValues>>;
            inst fn get_bindableElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_id() -> i32;
            inst fn get_index() -> i32;
            inst fn get_isDragGhost() -> bool;
            virtual(4) fn get_rootElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn remove_onDestroy(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>>>);
            inst fn remove_onGeometryChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>>>);
            inst fn set_animator(value: __il::Gc<crate::UnityEngine::UIElements::Experimental::ValueAnimation_1<crate::UnityEngine::UIElements::Experimental::StyleValues>>);
            inst fn set_bindableElement(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_id(value: i32);
            inst fn set_index(value: i32);
            inst fn set_isDragGhost(value: bool);
        }
    }
}
