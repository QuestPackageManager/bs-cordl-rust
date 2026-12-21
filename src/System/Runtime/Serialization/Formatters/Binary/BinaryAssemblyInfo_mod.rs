use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+BinaryAssemblyInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "BinaryAssemblyInfo", feature = "System+Runtime+Serialization+Formatters+Binary+BinaryAssemblyInfo")]
    class BinaryAssemblyInfo: __il::Il2CppObject {
        fields {
            pub assemblyString: __il::Gc<__il::Il2CppString>,
            pub assembly: __il::Gc<crate::System::Reflection::Assembly>,
        }
        methods {
            inst fn GetAssembly() -> __il::Gc<crate::System::Reflection::Assembly>;
            ctor fn New_Assembly1(assemblyString: __il::Gc<__il::Il2CppString>, assembly: __il::Gc<crate::System::Reflection::Assembly>);
            ctor fn New_Il2CppString0(assemblyString: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Assembly1(assemblyString: __il::Gc<__il::Il2CppString>, assembly: __il::Gc<crate::System::Reflection::Assembly>) = ".ctor";
            inst fn _ctor_Il2CppString0(assemblyString: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
