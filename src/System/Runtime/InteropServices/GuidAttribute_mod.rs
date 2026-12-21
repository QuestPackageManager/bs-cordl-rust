use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+GuidAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "GuidAttribute", feature = "System+Runtime+InteropServices+GuidAttribute")]
    class GuidAttribute: crate::System::Attribute {
        fields {
            pub _val: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(guid: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(guid: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
