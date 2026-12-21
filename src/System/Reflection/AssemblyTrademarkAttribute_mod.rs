use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyTrademarkAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyTrademarkAttribute", feature = "System+Reflection+AssemblyTrademarkAttribute")]
    class AssemblyTrademarkAttribute: crate::System::Attribute {
        fields {
            pub _Trademark_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(trademark: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(trademark: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
