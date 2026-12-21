use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+ComVisibleAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "ComVisibleAttribute", feature = "System+Runtime+InteropServices+ComVisibleAttribute")]
    class ComVisibleAttribute: crate::System::Attribute {
        fields {
            pub _val: bool,
        }
        methods {
            ctor fn New(visibility: bool);
            inst fn _ctor(visibility: bool) = ".ctor";
        }
    }
}
