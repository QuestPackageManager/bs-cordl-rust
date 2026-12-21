use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+WellKnownClientTypeEntry")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "WellKnownClientTypeEntry", feature = "System+Runtime+Remoting+WellKnownClientTypeEntry")]
    class WellKnownClientTypeEntry: crate::System::Runtime::Remoting::TypeEntry {
        fields {
            pub obj_type: __il::Gc<crate::System::Type>,
            pub obj_url: __il::Gc<__il::Il2CppString>,
            pub app_url: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(typeName: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>, objectUrl: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(typeName: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>, objectUrl: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_ApplicationUrl() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ObjectType() -> __il::Gc<crate::System::Type>;
            inst fn get_ObjectUrl() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
