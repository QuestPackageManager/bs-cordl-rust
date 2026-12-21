use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+ComCompatibleVersionAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "ComCompatibleVersionAttribute", feature = "System+Runtime+InteropServices+ComCompatibleVersionAttribute")]
    class ComCompatibleVersionAttribute: crate::System::Attribute {
        fields {
            pub _major: i32,
            pub _minor: i32,
            pub _build: i32,
            pub _revision: i32,
        }
        methods {
            ctor fn New(major: i32, minor: i32, build: i32, revision: i32);
            inst fn _ctor(major: i32, minor: i32, build: i32, revision: i32) = ".ctor";
        }
    }
}
