use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ContextMenu")]
cordl_type! {
    #[il2cpp("UnityEngine", "ContextMenu", feature = "UnityEngine+ContextMenu")]
    class ContextMenu: crate::System::Attribute {
        fields {
            pub menuItem: __il::Gc<__il::Il2CppString>,
            pub validate: bool,
            pub priority: i32,
        }
        methods {
            ctor fn New_Il2CppString0(itemName: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool1(itemName: __il::Gc<__il::Il2CppString>, isValidateFunction: bool);
            ctor fn New__cordl_bool_i32_2(itemName: __il::Gc<__il::Il2CppString>, isValidateFunction: bool, priority: i32);
            inst fn _ctor_Il2CppString0(itemName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool1(itemName: __il::Gc<__il::Il2CppString>, isValidateFunction: bool) = ".ctor";
            inst fn _ctor__cordl_bool_i32_2(itemName: __il::Gc<__il::Il2CppString>, isValidateFunction: bool, priority: i32) = ".ctor";
        }
    }
}
