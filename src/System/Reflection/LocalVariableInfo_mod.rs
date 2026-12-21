use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+LocalVariableInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "LocalVariableInfo", feature = "System+Reflection+LocalVariableInfo")]
    class LocalVariableInfo: __il::Il2CppObject {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
            pub is_pinned: bool,
            pub position: u16,
        }
        methods {
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
