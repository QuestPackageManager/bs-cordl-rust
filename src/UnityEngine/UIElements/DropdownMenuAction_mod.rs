use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DropdownMenuAction")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DropdownMenuAction", feature = "UnityEngine+UIElements+DropdownMenuAction")]
    class DropdownMenuAction: crate::UnityEngine::UIElements::DropdownMenuItem {
        fields {
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _status_k__BackingField: crate::UnityEngine::UIElements::DropdownMenuAction_Status,
            pub _eventInfo_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::DropdownMenuEventInfo>,
            pub _userData_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub actionCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>>>,
            pub actionStatusCallback: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>, crate::UnityEngine::UIElements::DropdownMenuAction_Status>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+DropdownMenuAction+Status")]
            pub Status = crate::UnityEngine::UIElements::DropdownMenuAction_Status;
        }
        methods {
            static fn AlwaysDisabled(a: __il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>) -> crate::UnityEngine::UIElements::DropdownMenuAction_Status;
            static fn AlwaysEnabled(a: __il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>) -> crate::UnityEngine::UIElements::DropdownMenuAction_Status;
            ctor fn New(actionName: __il::Gc<__il::Il2CppString>, actionCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>>>, actionStatusCallback: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>, crate::UnityEngine::UIElements::DropdownMenuAction_Status>>, userData: __il::Gc<__il::Il2CppObject>);
            inst fn UpdateActionStatus(eventInfo: __il::Gc<crate::UnityEngine::UIElements::DropdownMenuEventInfo>);
            inst fn _ctor(actionName: __il::Gc<__il::Il2CppString>, actionCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>>>, actionStatusCallback: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>, crate::UnityEngine::UIElements::DropdownMenuAction_Status>>, userData: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn set_eventInfo(value: __il::Gc<crate::UnityEngine::UIElements::DropdownMenuEventInfo>);
            inst fn set_status(value: crate::UnityEngine::UIElements::DropdownMenuAction_Status);
            inst fn set_userData(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DropdownMenuAction+Status")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DropdownMenuAction/Status")]
    enum DropdownMenuAction_Status: i32 {
        Checked = 4i32,
        Disabled = 2i32,
        Hidden = 8i32,
        None = 0i32,
        Normal = 1i32,
    }
}
