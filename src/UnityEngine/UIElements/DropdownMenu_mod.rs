use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DropdownMenu")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DropdownMenu", feature = "UnityEngine+UIElements+DropdownMenu")]
    class DropdownMenu: __il::Il2CppObject {
        fields {
            pub m_MenuItems: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::DropdownMenuItem>>>,
            pub m_DropdownMenuEventInfo: __il::Gc<crate::UnityEngine::UIElements::DropdownMenuEventInfo>,
            pub _repaintPanelBeforeDisplay_k__BackingField: bool,
        }
        methods {
            inst fn AppendAction_DropdownMenuAction_Status1(actionName: __il::Gc<__il::Il2CppString>, action: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>>>, status: crate::UnityEngine::UIElements::DropdownMenuAction_Status) = "AppendAction";
            inst fn AppendAction_Func_2_Il2CppObject0(actionName: __il::Gc<__il::Il2CppString>, action: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>>>, actionStatusCallback: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>, crate::UnityEngine::UIElements::DropdownMenuAction_Status>>, userData: __il::Gc<__il::Il2CppObject>) = "AppendAction";
            inst fn AppendSeparator(subMenuPath: __il::Gc<__il::Il2CppString>);
            inst fn InsertSeparator(subMenuPath: __il::Gc<__il::Il2CppString>, atIndex: i32);
            inst fn MenuItems() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::DropdownMenuItem>>>;
            ctor fn New();
            inst fn PrepareForDisplay(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn set_repaintPanelBeforeDisplay(value: bool);
        }
    }
}
