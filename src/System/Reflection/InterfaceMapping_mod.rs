use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+InterfaceMapping")]
cordl_type! {
    #[il2cpp("System.Reflection", "InterfaceMapping", feature = "System+Reflection+InterfaceMapping")]
    struct InterfaceMapping {
        fields {
            pub TargetType: __il::Gc<crate::System::Type>,
            pub InterfaceType: __il::Gc<crate::System::Type>,
            pub TargetMethods: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodInfo>>>,
            pub InterfaceMethods: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodInfo>>>,
        }
    }
}
