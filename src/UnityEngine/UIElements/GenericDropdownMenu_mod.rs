use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+GenericDropdownMenu")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "GenericDropdownMenu", feature = "UnityEngine+UIElements+GenericDropdownMenu")]
    class GenericDropdownMenu: crate::UnityEngine::UIElements::AbstractGenericMenu {
        fields {
            pub m_Items: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::GenericDropdownMenu_MenuItem>>>,
            pub m_MenuContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_OuterContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_ScrollView: __il::Gc<crate::UnityEngine::UIElements::ScrollView>,
            pub m_PanelRootVisualContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_TargetElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_DesiredRect: crate::UnityEngine::Rect,
            pub m_NavigationManipulator: __il::Gc<crate::UnityEngine::UIElements::KeyboardNavigationManipulator>,
            pub m_PositionTop: f32,
            pub m_PositionLeft: f32,
            pub m_ContentWidth: f32,
            pub m_FitContentWidth: bool,
            pub m_ShownAboveTarget: bool,
            pub _isSingleSelectionDropdown_k__BackingField: bool,
            pub _closeOnParentResize_k__BackingField: bool,
            pub onOpen: __il::Gc<crate::System::Action>,
            pub onClose: __il::Gc<crate::System::Action>,
            pub m_MousePosition: crate::UnityEngine::Vector2,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+GenericDropdownMenu+MenuItem")]
            pub MenuItem = crate::UnityEngine::UIElements::GenericDropdownMenu_MenuItem;
        }
        methods {
            virtual(6) fn AddDisabledItem(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool);
            virtual(4) fn AddItem_Action0(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool, action: __il::Gc<crate::System::Action>) = "AddItem";
            virtual(5) fn AddItem_Action_1_Il2CppObject1(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool, action: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, data: __il::Gc<__il::Il2CppObject>) = "AddItem";
            inst fn AddItem__cordl_bool_Il2CppObject2(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool, isEnabled: bool, data: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::UnityEngine::UIElements::GenericDropdownMenu_MenuItem> = "AddItem";
            virtual(7) fn AddSeparator(path: __il::Gc<__il::Il2CppString>);
            inst fn Apply_EventBase0(op: crate::UnityEngine::UIElements::KeyboardNavigationOperation, sourceEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>) = "Apply";
            inst fn Apply_KeyboardNavigationOperation1(op: crate::UnityEngine::UIElements::KeyboardNavigationOperation) -> bool = "Apply";
            inst fn ChangeSelectedIndex(newIndex: i32, previousIndex: i32);
            inst fn DoDropDown(position: crate::UnityEngine::Rect, targetElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, anchored: bool);
            virtual(8) fn DropDown_DropdownMenuSizeMode1(position: crate::UnityEngine::Rect, targetElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dropdownMenuSizeMode: crate::UnityEngine::UIElements::DropdownMenuSizeMode) = "DropDown";
            inst fn DropDown__cordl_bool0(position: crate::UnityEngine::Rect, targetElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, anchored: bool) = "DropDown";
            inst fn EnsureVisibilityInParent();
            inst fn GetLargestItemWidth() -> f32;
            inst fn GetSelectedIndex() -> i32;
            inst fn Hide(giveFocusBack: bool);
            ctor fn New();
            inst fn OnAttachToPanel(evt: __il::Gc<crate::UnityEngine::UIElements::AttachToPanelEvent>);
            inst fn OnContainerGeometryChanged(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnDetachFromPanel(evt: __il::Gc<crate::UnityEngine::UIElements::DetachFromPanelEvent>);
            inst fn OnFocusOut(evt: __il::Gc<crate::UnityEngine::UIElements::FocusOutEvent>);
            inst fn OnInitialDisplay(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnParentResized(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnPointerDown(evt: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn OnPointerMove(evt: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn OnPointerUp(evt: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn OnTargetElementDetachFromPanel(evt: __il::Gc<crate::UnityEngine::UIElements::DetachFromPanelEvent>);
            inst fn SetFitContentWidth(fit: bool);
            inst fn UpdateItem(itemName: __il::Gc<__il::Il2CppString>, isChecked: bool);
            inst fn UpdateSelection(target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn _Apply_g__UpdateSelectionDown_56_0(newIndex: i32, arg1: __il::ByRefMut<__il::ValueTypePadding<16>>) = "<Apply>g__UpdateSelectionDown|56_0";
            inst fn _Apply_g__UpdateSelectionUp_56_1(newIndex: i32, arg1: __il::ByRefMut<__il::ValueTypePadding<16>>) = "<Apply>g__UpdateSelectionUp|56_1";
            inst fn _ctor() = ".ctor";
            inst fn get_closeOnParentResize() -> bool;
            inst fn get_contentContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_isSingleSelectionDropdown() -> bool;
            inst fn set_closeOnParentResize(value: bool);
            inst fn set_isSingleSelectionDropdown(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+GenericDropdownMenu+MenuItem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "GenericDropdownMenu/MenuItem", feature = "UnityEngine+UIElements+GenericDropdownMenu+MenuItem")]
    class GenericDropdownMenu_MenuItem: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub action: __il::Gc<crate::System::Action>,
            pub actionUserData: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
