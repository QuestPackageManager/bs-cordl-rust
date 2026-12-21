use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+TypeInformation")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "TypeInformation", feature = "System+Runtime+Serialization+TypeInformation")]
    class TypeInformation: __il::Il2CppObject {
        fields {
            pub fullTypeName: __il::Gc<__il::Il2CppString>,
            pub assemblyString: __il::Gc<__il::Il2CppString>,
            pub hasTypeForwardedFrom: bool,
        }
        methods {
            ctor fn New(fullTypeName: __il::Gc<__il::Il2CppString>, assemblyString: __il::Gc<__il::Il2CppString>, hasTypeForwardedFrom: bool);
            inst fn _ctor(fullTypeName: __il::Gc<__il::Il2CppString>, assemblyString: __il::Gc<__il::Il2CppString>, hasTypeForwardedFrom: bool) = ".ctor";
            inst fn get_AssemblyString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_FullTypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
