use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseTreeView")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseTreeView", feature = "UnityEngine+UIElements+BaseTreeView")]
    class BaseTreeView: crate::UnityEngine::UIElements::BaseVerticalCollectionView, contract = BaseTreeView_Methods {
        fields {
            pub itemExpandedChanged: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::TreeViewExpansionChangedArgs>>>,
            pub m_AutoExpand: bool,
            pub m_ExpandedItemIds: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub _customIdent_k__BackingField: crate::System::Nullable_1<f32>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BaseTreeView+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::BaseTreeView_UxmlTraits;
        }
        methods {
            inst fn CollapseItem(id: i32, collapseAllChildren: bool, refresh: bool);
            inst fn CollapseItemByIndex(index: i32, collapseAll: bool);
            virtual(149) fn CreateDragAndDropController() -> __il::Gc<crate::UnityEngine::UIElements::ICollectionDragAndDropController>;
            virtual(145) fn CreateVirtualizationController();
            inst fn ExpandItem(id: i32, expandAllChildren: bool, refresh: bool);
            inst fn ExpandItemByIndex(index: i32, expandAll: bool);
            inst fn GetItemIndex(id: i32, expand: bool) -> i32;
            virtual(152) fn HandleItemNavigation(moveIn: bool, altPressed: bool) -> bool;
            inst fn IsExpanded(id: i32) -> bool;
            inst fn IsExpandedByIndex(index: i32) -> bool;
            ctor fn New_0();
            ctor fn New_i32_1(itemHeight: i32);
            inst fn OnCustomStyleResolved(evt: __il::Gc<crate::UnityEngine::UIElements::CustomStyleResolvedEvent>);
            inst fn OnItemExpandedChanged(arg: __il::Gc<crate::UnityEngine::UIElements::TreeViewExpansionChangedArgs>);
            inst fn OnItemIndexChanged(srcIndex: i32, dstIndex: i32);
            virtual(135) fn OnViewDataReady();
            inst fn SetSelectionById_IEnumerable_1_1(ids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) = "SetSelectionById";
            inst fn SetSelectionById_i32_0(id: i32) = "SetSelectionById";
            inst fn SetSelectionInternalById(ids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, sendNotification: bool);
            virtual(147) fn SetViewController(controller: __il::Gc<crate::UnityEngine::UIElements::CollectionViewController>);
            inst fn _SetSelectionInternalById_b__60_0(id: i32) -> i32 = "<SetSelectionInternalById>b__60_0";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(itemHeight: i32) = ".ctor";
            inst fn get_autoExpand() -> bool;
            inst fn get_customIdent() -> crate::System::Nullable_1<f32>;
            inst fn get_expandedItemIds() -> __il::Gc<crate::System::Collections::Generic::List_1<i32>>;
            inst fn get_itemsSource() -> __il::Gc<crate::System::Collections::IList>;
            inst fn get_viewController() -> __il::Gc<crate::UnityEngine::UIElements::BaseTreeViewController>;
            inst fn set_autoExpand(value: bool);
            inst fn set_customIdent(value: crate::System::Nullable_1<f32>);
            inst fn set_expandedItemIds(value: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn set_itemsSource(value: __il::Gc<crate::System::Collections::IList>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseTreeView+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseTreeView/UxmlTraits", feature = "UnityEngine+UIElements+BaseTreeView+UxmlTraits")]
    class BaseTreeView_UxmlTraits: crate::UnityEngine::UIElements::BaseVerticalCollectionView_UxmlTraits {
        fields {
            pub m_AutoExpand: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
