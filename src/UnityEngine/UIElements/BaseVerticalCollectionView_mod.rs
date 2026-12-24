use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseVerticalCollectionView")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseVerticalCollectionView", feature = "UnityEngine+UIElements+BaseVerticalCollectionView")]
    class BaseVerticalCollectionView: crate::UnityEngine::UIElements::BindableElement, contract = BaseVerticalCollectionView_Methods {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub itemsChosen: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>>>,
            pub selectionChanged: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>>>,
            pub selectedIndicesChanged: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>>>,
            pub itemIndexChanged: __il::Gc<crate::System::Action_2<i32, i32>>,
            pub itemsSourceChanged: __il::Gc<crate::System::Action>,
            pub m_SelectionNotChanged: __il::Gc<crate::System::Action>,
            pub canStartDrag: __il::Gc<crate::System::Func_2<crate::UnityEngine::UIElements::CanStartDragArgs, bool>>,
            pub setupDragAndDrop: __il::Gc<crate::System::Func_2<crate::UnityEngine::UIElements::SetupDragAndDropArgs, crate::UnityEngine::UIElements::StartDragArgs>>,
            pub dragAndDropUpdate: __il::Gc<crate::System::Func_2<crate::UnityEngine::UIElements::HandleDragAndDropArgs, crate::UnityEngine::UIElements::DragVisualMode>>,
            pub handleDrop: __il::Gc<crate::System::Func_2<crate::UnityEngine::UIElements::HandleDragAndDropArgs, crate::UnityEngine::UIElements::DragVisualMode>>,
            pub m_SelectionType: crate::UnityEngine::UIElements::SelectionType,
            pub allowSingleClickChoice: bool,
            pub m_HorizontalScrollingEnabled: bool,
            pub m_ShowAlternatingRowBackgrounds: crate::UnityEngine::UIElements::AlternatingRowBackground,
            pub m_FixedItemHeight: f32,
            pub m_ItemHeightIsInline: bool,
            pub m_VirtualizationMethod: crate::UnityEngine::UIElements::CollectionVirtualizationMethod,
            pub m_ScrollView: __il::Gc<crate::UnityEngine::UIElements::ScrollView>,
            pub m_ViewController: __il::Gc<crate::UnityEngine::UIElements::CollectionViewController>,
            pub m_VirtualizationController: __il::Gc<crate::UnityEngine::UIElements::CollectionVirtualizationController>,
            pub m_NavigationManipulator: __il::Gc<crate::UnityEngine::UIElements::KeyboardNavigationManipulator>,
            pub serializedVirtualizationData: __il::Gc<crate::UnityEngine::UIElements::SerializedVirtualizationData>,
            pub m_SelectedIds: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_Selection: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView_Selection>,
            pub m_LastHeight: f32,
            pub m_RangeSelectionDirection: crate::UnityEngine::UIElements::BaseVerticalCollectionView_RangeSelectionDirection,
            pub m_Dragger: __il::Gc<crate::UnityEngine::UIElements::ListViewDragger>,
            pub m_ItemIndexChangedCallback: __il::Gc<crate::System::Action_2<i32, i32>>,
            pub m_ItemsSourceChangedCallback: __il::Gc<crate::System::Action>,
            pub m_RebuildScheduled: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
            pub _pointerProcessingState_k__BackingField: crate::UnityEngine::UIElements::BaseVerticalCollectionView_pointerProcessingStateEnum,
            pub _currentPointerButton_k__BackingField: i32,
            pub m_PreviousRefreshedCount: i32,
            pub m_TouchDownPosition: crate::UnityEngine::Vector3,
            pub m_LastPointerDownTimeStamp: i64,
            pub m_PointerDownCount: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BaseVerticalCollectionView+RangeSelectionDirection")]
            pub RangeSelectionDirection = crate::UnityEngine::UIElements::BaseVerticalCollectionView_RangeSelectionDirection;
            #[cfg(feature = "UnityEngine+UIElements+BaseVerticalCollectionView+Selection")]
            pub Selection = crate::UnityEngine::UIElements::BaseVerticalCollectionView_Selection;
            #[cfg(feature = "UnityEngine+UIElements+BaseVerticalCollectionView+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::BaseVerticalCollectionView_UxmlTraits;
            #[cfg(feature = "UnityEngine+UIElements+BaseVerticalCollectionView+pointerProcessingStateEnum")]
            pub pointerProcessingStateEnum = crate::UnityEngine::UIElements::BaseVerticalCollectionView_pointerProcessingStateEnum;
        }
        methods {
            inst fn AddToSelectionWithoutValidation(index: i32);
            inst fn AddToSelection_ReadOnlySpan_1_1(indexes: crate::System::ReadOnlySpan_1<i32>) = "AddToSelection";
            inst fn AddToSelection_i32_0(index: i32) = "AddToSelection";
            inst fn Apply_EventBase1(op: crate::UnityEngine::UIElements::KeyboardNavigationOperation, sourceEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>) = "Apply";
            inst fn Apply__cordl_bool__cordl_bool0(op: crate::UnityEngine::UIElements::KeyboardNavigationOperation, shiftKey: bool, altKey: bool) -> bool = "Apply";
            inst fn ClearSelection();
            inst fn ClearSelectionWithoutValidation();
            abstract(149) fn CreateDragAndDropController() -> __il::Gc<crate::UnityEngine::UIElements::ICollectionDragAndDropController>;
            virtual(148) fn CreateDragger() -> __il::Gc<crate::UnityEngine::UIElements::ListViewDragger>;
            abstract(146) fn CreateViewController() -> __il::Gc<crate::UnityEngine::UIElements::CollectionViewController>;
            virtual(145) fn CreateVirtualizationController_0() = "CreateVirtualizationController";
            inst fn CreateVirtualizationController_1<T>() = "CreateVirtualizationController";
            inst fn DoRangeSelection(rangeSelectionFinalIndex: i32);
            inst fn DoSelect(localPosition: crate::UnityEngine::Vector2, mouseButton: i32, clickCount: i32, actionKey: bool, shiftKey: bool);
            virtual(12) fn ExecuteDefaultAction(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn GetOrCreateViewController() -> __il::Gc<crate::UnityEngine::UIElements::CollectionViewController>;
            inst fn GetOrCreateVirtualizationController() -> __il::Gc<crate::UnityEngine::UIElements::CollectionVirtualizationController>;
            inst fn GetRootElementForId(id: i32) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            virtual(8) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            virtual(152) fn HandleItemNavigation(moveIn: bool, altKey: bool) -> bool;
            inst fn HasCanStartDrag() -> bool;
            virtual(150) fn HasValidDataAndBindings() -> bool;
            inst fn InitializeDragAndDropController(enableReordering: bool);
            inst fn MatchesExistingSelection(indices: crate::System::ReadOnlySpan_1<i32>) -> bool;
            ctor fn New_0();
            ctor fn New_IList_f32_1(itemsSource: __il::Gc<crate::System::Collections::IList>, itemHeight: f32);
            inst fn NotifyOfSelectionChange();
            inst fn OnAttachToPanel(evt: __il::Gc<crate::UnityEngine::UIElements::AttachToPanelEvent>);
            inst fn OnCustomStyleResolved(e: __il::Gc<crate::UnityEngine::UIElements::CustomStyleResolvedEvent>);
            inst fn OnDetachFromPanel(evt: __il::Gc<crate::UnityEngine::UIElements::DetachFromPanelEvent>);
            inst fn OnItemIndexChanged(srcIndex: i32, dstIndex: i32);
            inst fn OnItemsSourceChanged();
            inst fn OnPointerCancel(evt: __il::Gc<crate::UnityEngine::UIElements::PointerCancelEvent>);
            inst fn OnPointerDown(evt: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn OnPointerMove(evt: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn OnPointerUp(evt: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn OnScroll(offset: crate::UnityEngine::Vector2);
            inst fn OnSizeChanged(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            virtual(135) fn OnViewDataReady();
            virtual(151) fn PostRefresh();
            inst fn ProcessPointerDown(evt: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>);
            inst fn ProcessPointerUp(evt: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>);
            inst fn ProcessSingleClick(clickedIndex: i32);
            inst fn RaiseCanStartDrag(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>, ids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, modifiers: crate::UnityEngine::EventModifiers) -> bool;
            inst fn RaiseDrop(pointerPosition: crate::UnityEngine::Vector2, dragAndDropArgs: crate::UnityEngine::UIElements::DragAndDropArgs) -> crate::UnityEngine::UIElements::DragVisualMode;
            inst fn RaiseHandleDragAndDrop(pointerPosition: crate::UnityEngine::Vector2, dragAndDropArgs: crate::UnityEngine::UIElements::DragAndDropArgs) -> crate::UnityEngine::UIElements::DragVisualMode;
            inst fn RaiseSetupDragAndDrop(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>, ids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, args: crate::UnityEngine::UIElements::StartDragArgs) -> crate::UnityEngine::UIElements::StartDragArgs;
            inst fn Rebuild();
            inst fn RefreshItems();
            inst fn RefreshSelection();
            inst fn RemoveFromSelection(index: i32);
            inst fn RemoveFromSelectionWithoutValidation(index: i32);
            inst fn Resize(_cordl_size: crate::UnityEngine::Vector2);
            inst fn ResolveItemHeight(height: f32) -> f32;
            inst fn ScheduleRebuild();
            inst fn ScrollToItem(index: i32);
            inst fn ScrollToItemById(id: i32);
            inst fn SelectAll();
            inst fn SetSelectionInternal_IEnumerable_1_0(indices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, sendNotification: bool) = "SetSelectionInternal";
            inst fn SetSelectionInternal_ReadOnlySpan_1_1(indices: crate::System::ReadOnlySpan_1<i32>, sendNotification: bool) = "SetSelectionInternal";
            inst fn SetSelectionWithoutNotify(indices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            inst fn SetSelection_ReadOnlySpan_1_1(indices: crate::System::ReadOnlySpan_1<i32>) = "SetSelection";
            inst fn SetSelection_i32_0(index: i32) = "SetSelection";
            virtual(147) fn SetViewController(controller: __il::Gc<crate::UnityEngine::UIElements::CollectionViewController>);
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn _Apply_g__HandleSelectionAndScroll_216_0(index: i32, arg1: __il::ByRefMut<__il::ValueTypePadding<16>>) = "<Apply>g__HandleSelectionAndScroll|216_0";
            inst fn _RefreshSelection_g__NotifyIfChanged_205_0(arg0: __il::ByRefMut<__il::ValueTypePadding<24>>) = "<RefreshSelection>g__NotifyIfChanged|205_0";
            inst fn __ctor_b__191_0(v: f32) = "<.ctor>b__191_0";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IList_f32_1(itemsSource: __il::Gc<crate::System::Collections::IList>, itemHeight: f32) = ".ctor";
            inst fn get_activeItems() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>>>;
            virtual(138) fn get_contentContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_dragger() -> __il::Gc<crate::UnityEngine::UIElements::ListViewDragger>;
            inst fn get_fixedItemHeight() -> f32;
            inst fn get_horizontalScrollingEnabled() -> bool;
            inst fn get_isRebuildScheduled() -> bool;
            inst fn get_itemsSource() -> __il::Gc<crate::System::Collections::IList>;
            inst fn get_reorderable() -> bool;
            inst fn get_scrollView() -> __il::Gc<crate::UnityEngine::UIElements::ScrollView>;
            inst fn get_selectedIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            inst fn get_selectedIndex() -> i32;
            inst fn get_selectedIndices() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            inst fn get_selectedItem() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_selectedItems() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_selectionType() -> crate::UnityEngine::UIElements::SelectionType;
            inst fn get_showAlternatingRowBackgrounds() -> crate::UnityEngine::UIElements::AlternatingRowBackground;
            inst fn get_showBorder() -> bool;
            inst fn get_viewController() -> __il::Gc<crate::UnityEngine::UIElements::CollectionViewController>;
            inst fn get_virtualizationController() -> __il::Gc<crate::UnityEngine::UIElements::CollectionVirtualizationController>;
            inst fn get_virtualizationMethod() -> crate::UnityEngine::UIElements::CollectionVirtualizationMethod;
            inst fn set_currentPointerButton(value: i32);
            inst fn set_fixedItemHeight(value: f32);
            inst fn set_horizontalScrollingEnabled(value: bool);
            inst fn set_itemsSource(value: __il::Gc<crate::System::Collections::IList>);
            inst fn set_pointerProcessingState(value: crate::UnityEngine::UIElements::BaseVerticalCollectionView_pointerProcessingStateEnum);
            inst fn set_reorderable(value: bool);
            inst fn set_selectedIndex(value: i32);
            inst fn set_selectionType(value: crate::UnityEngine::UIElements::SelectionType);
            inst fn set_showAlternatingRowBackgrounds(value: crate::UnityEngine::UIElements::AlternatingRowBackground);
            inst fn set_showBorder(value: bool);
            inst fn set_virtualizationMethod(value: crate::UnityEngine::UIElements::CollectionVirtualizationMethod);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+BaseVerticalCollectionView+RangeSelectionDirection"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseVerticalCollectionView/RangeSelectionDirection")]
    enum BaseVerticalCollectionView_RangeSelectionDirection: i32 {
        Down = 1i32,
        None = 0i32,
        Up = -1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseVerticalCollectionView+Selection")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseVerticalCollectionView/Selection", feature = "UnityEngine+UIElements+BaseVerticalCollectionView+Selection")]
    class BaseVerticalCollectionView_Selection: __il::Il2CppObject {
        fields {
            pub m_IndexLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub m_IdLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub m_MinIndex: i32,
            pub m_MaxIndex: i32,
            pub _selectedIds_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub items: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn AddId(id: i32);
            inst fn AddIndex(index: i32, obj: __il::Gc<__il::Il2CppObject>);
            inst fn Clear();
            inst fn ClearIds();
            inst fn ClearIndices();
            inst fn ClearItems();
            inst fn ContainsId(id: i32) -> bool;
            inst fn ContainsIndex(index: i32) -> bool;
            inst fn FirstIndex() -> i32;
            inst fn FirstObject() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn RemoveId(id: i32);
            inst fn TryRemove(index: i32) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_capacity() -> i32;
            inst fn get_idCount() -> i32;
            inst fn get_indexCount() -> i32;
            inst fn get_maxIndex() -> i32;
            inst fn get_minIndex() -> i32;
            inst fn get_selectedIds() -> __il::Gc<crate::System::Collections::Generic::List_1<i32>>;
            inst fn set_capacity(value: i32);
            inst fn set_selectedIds(value: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseVerticalCollectionView+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseVerticalCollectionView/UxmlTraits", feature = "UnityEngine+UIElements+BaseVerticalCollectionView+UxmlTraits")]
    class BaseVerticalCollectionView_UxmlTraits: crate::UnityEngine::UIElements::BindableElement_UxmlTraits {
        fields {
            pub m_VirtualizationMethod: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::CollectionVirtualizationMethod>>,
            pub m_FixedItemHeight: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_ShowBorder: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_SelectionType: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::SelectionType>>,
            pub m_ShowAlternatingRowBackgrounds: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::AlternatingRowBackground>>,
            pub m_Reorderable: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_HorizontalScrollingEnabled: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+BaseVerticalCollectionView+pointerProcessingStateEnum"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseVerticalCollectionView/pointerProcessingStateEnum")]
    enum BaseVerticalCollectionView_pointerProcessingStateEnum: i32 {
        None = 0i32,
        PointerDown = 1i32,
    }
}
