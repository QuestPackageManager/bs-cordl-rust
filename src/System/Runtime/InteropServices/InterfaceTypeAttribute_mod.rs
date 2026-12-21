use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+InterfaceTypeAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "InterfaceTypeAttribute", feature = "System+Runtime+InteropServices+InterfaceTypeAttribute")]
    class InterfaceTypeAttribute: crate::System::Attribute {
        fields {
            pub _val: crate::System::Runtime::InteropServices::ComInterfaceType,
        }
        methods {
            ctor fn New(interfaceType: crate::System::Runtime::InteropServices::ComInterfaceType);
            inst fn _ctor(interfaceType: crate::System::Runtime::InteropServices::ComInterfaceType) = ".ctor";
        }
    }
}
