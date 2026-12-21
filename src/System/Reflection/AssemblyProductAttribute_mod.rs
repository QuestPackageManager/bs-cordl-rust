use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyProductAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyProductAttribute", feature = "System+Reflection+AssemblyProductAttribute")]
    class AssemblyProductAttribute: crate::System::Attribute {
        fields {
            pub _Product_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(product: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(product: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
