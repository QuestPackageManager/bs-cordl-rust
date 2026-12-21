use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+WellKnownServiceTypeEntry")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "WellKnownServiceTypeEntry", feature = "System+Runtime+Remoting+WellKnownServiceTypeEntry")]
    class WellKnownServiceTypeEntry: crate::System::Runtime::Remoting::TypeEntry {
        fields {
            pub obj_type: __il::Gc<crate::System::Type>,
            pub obj_uri: __il::Gc<__il::Il2CppString>,
            pub obj_mode: crate::System::Runtime::Remoting::WellKnownObjectMode,
        }
        methods {
            ctor fn New(typeName: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>, objectUri: __il::Gc<__il::Il2CppString>, mode: crate::System::Runtime::Remoting::WellKnownObjectMode);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(typeName: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>, objectUri: __il::Gc<__il::Il2CppString>, mode: crate::System::Runtime::Remoting::WellKnownObjectMode) = ".ctor";
            inst fn get_Mode() -> crate::System::Runtime::Remoting::WellKnownObjectMode;
            inst fn get_ObjectType() -> __il::Gc<crate::System::Type>;
            inst fn get_ObjectUri() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
