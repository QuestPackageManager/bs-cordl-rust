use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseListView")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseListView", feature = "UnityEngine+UIElements+BaseListView")]
    class BaseListView: crate::UnityEngine::UIElements::BaseVerticalCollectionView, fields_at = 0x3c4, contract = BaseListView_Methods {
        fields {
            pub m_ShowBoundCollectionSize: bool,
            pub m_ShowFoldoutHeader: bool,
            pub m_HeaderTitle: __il::Gc<__il::Il2CppString>,
            pub drawnHeader: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_MakeHeader: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub drawnFooter: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_MakeFooter: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_ShowAddRemoveFooter: bool,
            pub itemsAdded: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>>>,
            pub itemsRemoved: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>>>,
            pub itemsSourceSizeChanged: __il::Gc<crate::System::Action>,
            pub m_TrackedItem: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
            pub m_TrackCount: __il::Gc<crate::System::Action>,
            pub m_WhileAutoAssign: __il::Gc<crate::System::Func_1<bool>>,
            pub m_BindingSourceSelectionMode: crate::UnityEngine::UIElements::BindingSourceSelectionMode,
            pub m_ListViewLabel: __il::Gc<crate::UnityEngine::UIElements::Label>,
            pub m_Foldout: __il::Gc<crate::UnityEngine::UIElements::Foldout>,
            pub m_ArraySizeField: __il::Gc<crate::UnityEngine::UIElements::TextField>,
            pub m_IsOverMultiEditLimit: bool,
            pub m_Footer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_AddButton: __il::Gc<crate::UnityEngine::UIElements::Button>,
            pub m_RemoveButton: __il::Gc<crate::UnityEngine::UIElements::Button>,
            pub m_ItemAddedCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>>>,
            pub m_ItemRemovedCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>>>,
            pub m_ItemsSourceSizeChangedCallback: __il::Gc<crate::System::Action>,
            pub m_ReorderMode: crate::UnityEngine::UIElements::ListViewReorderMode,
            pub reorderModeChanged: __il::Gc<crate::System::Action>,
            pub m_NoneElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_MakeNoneElement: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_AllowAdd: bool,
            pub m_OverridingAddButtonBehavior: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::BaseListView>, __il::Gc<crate::UnityEngine::UIElements::Button>>>,
            pub m_OnAdd: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseListView>>>,
            pub m_AllowRemove: bool,
            pub m_OnRemove: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseListView>>>,
            pub m_MaxMultiEditStr: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BaseListView+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::BaseListView_UxmlTraits;
        }
        methods {
            inst fn AddFoldout();
            inst fn AddItems(itemCount: i32);
            virtual(149) fn CreateDragAndDropController() -> __il::Gc<crate::UnityEngine::UIElements::ICollectionDragAndDropController>;
            virtual(148) fn CreateDragger() -> __il::Gc<crate::UnityEngine::UIElements::ListViewDragger>;
            virtual(145) fn CreateVirtualizationController();
            inst fn EnableFooter(enabled: bool);
            virtual(152) fn HandleItemNavigation(moveIn: bool, altPressed: bool) -> bool;
            ctor fn New_0();
            ctor fn New_IList_f32_1(itemsSource: __il::Gc<crate::System::Collections::IList>, itemHeight: f32);
            inst fn OnAddClicked();
            inst fn OnAfterAddClicked(itemsCountPreCallback: i32);
            inst fn OnArraySizeFieldChanged(evt: __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<__il::Gc<__il::Il2CppString>>>);
            inst fn OnItemAdded(indices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            inst fn OnItemsRemoved(indices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            inst fn OnItemsSourceSizeChanged();
            inst fn OnRemoveClicked();
            virtual(151) fn PostRefresh();
            inst fn RemoveFoldout();
            virtual(147) fn SetViewController(controller: __il::Gc<crate::UnityEngine::UIElements::CollectionViewController>);
            inst fn SetupArraySizeField();
            inst fn UpdateArraySizeField();
            inst fn UpdateListViewLabel();
            inst fn UpdateRemoveButton();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IList_f32_1(itemsSource: __il::Gc<crate::System::Collections::IList>, itemHeight: f32) = ".ctor";
            inst fn _get_trackCount_b__65_0() = "<get_trackCount>b__65_0";
            inst fn _get_untilManualBindingSourceSelectionMode_b__68_0() -> bool = "<get_untilManualBindingSourceSelectionMode>b__68_0";
            inst fn add_reorderModeChanged(value: __il::Gc<crate::System::Action>);
            inst fn get_allowAdd() -> bool;
            inst fn get_allowRemove() -> bool;
            inst fn get_autoAssignSource() -> bool;
            inst fn get_bindingSourceSelectionMode() -> crate::UnityEngine::UIElements::BindingSourceSelectionMode;
            inst fn get_footer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_headerTitle() -> __il::Gc<__il::Il2CppString>;
            inst fn get_makeFooter() -> __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_makeHeader() -> __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_makeNoneElement() -> __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_onAdd() -> __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseListView>>>;
            inst fn get_onRemove() -> __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseListView>>>;
            inst fn get_overridingAddButtonBehavior() -> __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::BaseListView>, __il::Gc<crate::UnityEngine::UIElements::Button>>>;
            inst fn get_reorderMode() -> crate::UnityEngine::UIElements::ListViewReorderMode;
            inst fn get_showAddRemoveFooter() -> bool;
            inst fn get_showBoundCollectionSize() -> bool;
            inst fn get_showFoldoutHeader() -> bool;
            inst fn get_trackCount() -> __il::Gc<crate::System::Action>;
            inst fn get_trackItemCount() -> __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>;
            inst fn get_untilManualBindingSourceSelectionMode() -> __il::Gc<crate::System::Func_1<bool>>;
            inst fn get_viewController() -> __il::Gc<crate::UnityEngine::UIElements::BaseListViewController>;
            inst fn remove_reorderModeChanged(value: __il::Gc<crate::System::Action>);
            inst fn set_allowAdd(value: bool);
            inst fn set_allowRemove(value: bool);
            inst fn set_bindingSourceSelectionMode(value: crate::UnityEngine::UIElements::BindingSourceSelectionMode);
            inst fn set_headerTitle(value: __il::Gc<__il::Il2CppString>);
            inst fn set_makeFooter(value: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            inst fn set_makeHeader(value: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            inst fn set_makeNoneElement(value: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            inst fn set_onAdd(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseListView>>>);
            inst fn set_onRemove(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseListView>>>);
            inst fn set_overridingAddButtonBehavior(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::BaseListView>, __il::Gc<crate::UnityEngine::UIElements::Button>>>);
            inst fn set_reorderMode(value: crate::UnityEngine::UIElements::ListViewReorderMode);
            inst fn set_showAddRemoveFooter(value: bool);
            inst fn set_showBoundCollectionSize(value: bool);
            inst fn set_showFoldoutHeader(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseListView+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseListView/UxmlTraits", feature = "UnityEngine+UIElements+BaseListView+UxmlTraits")]
    class BaseListView_UxmlTraits: crate::UnityEngine::UIElements::BaseVerticalCollectionView_UxmlTraits {
        fields {
            pub m_ShowFoldoutHeader: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_HeaderTitle: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_ShowAddRemoveFooter: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_AllowAdd: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_AllowRemove: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_ReorderMode: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::ListViewReorderMode>>,
            pub m_ShowBoundCollectionSize: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_BindingSourceSelectionMode: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::BindingSourceSelectionMode>>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
