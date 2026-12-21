use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+Emit+LocalBuilder")]
cordl_type! {
    #[il2cpp("System.Reflection.Emit", "LocalBuilder", feature = "System+Reflection+Emit+LocalBuilder")]
    class LocalBuilder: crate::System::Reflection::LocalVariableInfo {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub ilgen: __il::Gc<crate::System::Reflection::Emit::ILGenerator>,
            pub startOffset: i32,
            pub endOffset: i32,
        }
    }
}
