use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HLSLArray")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HLSLArray", feature = "UnityEngine+Rendering+HLSLArray")]
    class HLSLArray: crate::System::Attribute {
        fields {
            pub arraySize: i32,
            pub elementType: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(arraySize: i32, elementType: __il::Gc<crate::System::Type>);
            inst fn _ctor(arraySize: i32, elementType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
