use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+ClassInterfaceAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "ClassInterfaceAttribute", feature = "System+Runtime+InteropServices+ClassInterfaceAttribute")]
    class ClassInterfaceAttribute: crate::System::Attribute {
        fields {
            pub _val: crate::System::Runtime::InteropServices::ClassInterfaceType,
        }
        methods {
            ctor fn New(classInterfaceType: crate::System::Runtime::InteropServices::ClassInterfaceType);
            inst fn _ctor(classInterfaceType: crate::System::Runtime::InteropServices::ClassInterfaceType) = ".ctor";
        }
    }
}
