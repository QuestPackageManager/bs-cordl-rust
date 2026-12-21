use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DragAndDropArgs")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DragAndDropArgs", feature = "UnityEngine+UIElements+DragAndDropArgs")]
    struct DragAndDropArgs {
        implements {
            crate::UnityEngine::UIElements::IListDragAndDropArgs,
        }
        fields {
            pub _target_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _insertAtIndex_k__BackingField: i32,
            pub _parentId_k__BackingField: i32,
            pub _childIndex_k__BackingField: i32,
            pub _dragAndDropPosition_k__BackingField: crate::UnityEngine::UIElements::DragAndDropPosition,
            pub _dragAndDropData_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::DragAndDropData>,
            pub _modifiers_k__BackingField: crate::UnityEngine::EventModifiers,
        }
        methods {
            inst fn get_childIndex() -> i32;
            inst fn get_dragAndDropData() -> __il::Gc<crate::UnityEngine::UIElements::DragAndDropData>;
            inst fn get_dragAndDropPosition() -> crate::UnityEngine::UIElements::DragAndDropPosition;
            inst fn get_insertAtIndex() -> i32;
            inst fn get_parentId() -> i32;
            inst fn set_childIndex(value: i32);
            inst fn set_dragAndDropData(value: __il::Gc<crate::UnityEngine::UIElements::DragAndDropData>);
            inst fn set_dragAndDropPosition(value: crate::UnityEngine::UIElements::DragAndDropPosition);
            inst fn set_insertAtIndex(value: i32);
            inst fn set_modifiers(value: crate::UnityEngine::EventModifiers);
            inst fn set_parentId(value: i32);
            inst fn set_target(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
