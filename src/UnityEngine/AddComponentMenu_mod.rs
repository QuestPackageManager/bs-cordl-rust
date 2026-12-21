use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddComponentMenu")]
cordl_type! {
    #[il2cpp("UnityEngine", "AddComponentMenu", feature = "UnityEngine+AddComponentMenu")]
    class AddComponentMenu: crate::System::Attribute {
        fields {
            pub m_AddComponentMenu: __il::Gc<__il::Il2CppString>,
            pub m_Ordering: i32,
        }
        methods {
            ctor fn New_Il2CppString0(menuName: __il::Gc<__il::Il2CppString>);
            ctor fn New_i32_1(menuName: __il::Gc<__il::Il2CppString>, order: i32);
            inst fn _ctor_Il2CppString0(menuName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_1(menuName: __il::Gc<__il::Il2CppString>, order: i32) = ".ctor";
        }
    }
}
