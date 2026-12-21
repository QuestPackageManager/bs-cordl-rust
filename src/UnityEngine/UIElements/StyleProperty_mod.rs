use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleProperty", feature = "UnityEngine+UIElements+StyleProperty")]
    class StyleProperty: __il::Il2CppObject {
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Line: i32,
            pub m_Values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleValueHandle>>,
            pub isCustomProperty: bool,
            pub requireVariableResolve: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_values() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleValueHandle>>;
        }
    }
}
