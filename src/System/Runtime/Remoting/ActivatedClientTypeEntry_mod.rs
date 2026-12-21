use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+ActivatedClientTypeEntry")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "ActivatedClientTypeEntry", feature = "System+Runtime+Remoting+ActivatedClientTypeEntry")]
    class ActivatedClientTypeEntry: crate::System::Runtime::Remoting::TypeEntry {
        fields {
            pub applicationUrl: __il::Gc<__il::Il2CppString>,
            pub obj_type: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(typeName: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>, appUrl: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(typeName: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>, appUrl: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_ApplicationUrl() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ContextAttributes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Remoting::Contexts::IContextAttribute>>>;
            inst fn get_ObjectType() -> __il::Gc<crate::System::Type>;
        }
    }
}
