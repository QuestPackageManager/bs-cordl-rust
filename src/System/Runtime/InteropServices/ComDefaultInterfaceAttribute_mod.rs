use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+ComDefaultInterfaceAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "ComDefaultInterfaceAttribute", feature = "System+Runtime+InteropServices+ComDefaultInterfaceAttribute")]
    class ComDefaultInterfaceAttribute: crate::System::Attribute {
        fields {
            pub _val: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(defaultInterface: __il::Gc<crate::System::Type>);
            inst fn _ctor(defaultInterface: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
