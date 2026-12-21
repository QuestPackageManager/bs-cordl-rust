use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+ActivatedServiceTypeEntry")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "ActivatedServiceTypeEntry", feature = "System+Runtime+Remoting+ActivatedServiceTypeEntry")]
    class ActivatedServiceTypeEntry: crate::System::Runtime::Remoting::TypeEntry {
        fields {
            pub obj_type: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(typeName: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(typeName: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_ObjectType() -> __il::Gc<crate::System::Type>;
        }
    }
}
