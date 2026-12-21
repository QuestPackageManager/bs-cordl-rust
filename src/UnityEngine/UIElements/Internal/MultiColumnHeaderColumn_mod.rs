use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Internal+MultiColumnHeaderColumn")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "MultiColumnHeaderColumn", feature = "UnityEngine+UIElements+Internal+MultiColumnHeaderColumn")]
    class MultiColumnHeaderColumn: crate::UnityEngine::UIElements::VisualElement {
        fields {
            pub m_ContentContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_Content: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_SortIndicatorContainer: __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnHeaderColumnSortIndicator>,
            pub m_ScheduledHeaderTemplateUpdate: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
            pub _clickable_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Clickable>,
            pub _mover_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Internal::ColumnMover>,
            pub _column_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Column>,
        }
        methods {
            inst fn BindHeaderContent();
            inst fn CreateDefaultHeaderContent() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn DefaultBindHeaderContent(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn DestroyHeaderContent();
            inst fn Dispose();
            inst fn InitManipulators();
            ctor fn New(column: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn OnColumnChanged(c: __il::Gc<crate::UnityEngine::UIElements::Column>, role: crate::UnityEngine::UIElements::ColumnDataType);
            inst fn OnColumnResized(c: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn OnMoverChanged(mv: __il::Gc<crate::UnityEngine::UIElements::Internal::ColumnMover>);
            inst fn UnbindHeaderContent();
            inst fn UpdateDataFromColumn();
            inst fn UpdateGeometryFromColumn();
            inst fn UpdateHeaderTemplate();
            inst fn _ctor(column: __il::Gc<crate::UnityEngine::UIElements::Column>) = ".ctor";
            inst fn get_clickable() -> __il::Gc<crate::UnityEngine::UIElements::Clickable>;
            inst fn get_column() -> __il::Gc<crate::UnityEngine::UIElements::Column>;
            inst fn get_content() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_isContentBound() -> bool;
            inst fn get_mover() -> __il::Gc<crate::UnityEngine::UIElements::Internal::ColumnMover>;
            inst fn set_clickable(value: __il::Gc<crate::UnityEngine::UIElements::Clickable>);
            inst fn set_column(value: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn set_content(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_isContentBound(value: bool);
            inst fn set_mover(value: __il::Gc<crate::UnityEngine::UIElements::Internal::ColumnMover>);
            inst fn set_sortOrderLabel(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
