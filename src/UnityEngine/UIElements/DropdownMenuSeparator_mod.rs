use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DropdownMenuSeparator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DropdownMenuSeparator", feature = "UnityEngine+UIElements+DropdownMenuSeparator")]
    class DropdownMenuSeparator: crate::UnityEngine::UIElements::DropdownMenuItem {
        fields {
            pub _subMenuPath_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(subMenuPath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(subMenuPath: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_subMenuPath() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
