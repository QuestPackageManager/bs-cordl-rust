use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+ReadCommandArray")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "ReadCommandArray", feature = "Unity+IO+LowLevel+Unsafe+ReadCommandArray")]
    struct ReadCommandArray {
        fields {
            pub ReadCommands: __il::Gc<__il::Il2CppObject>,
            pub CommandCount: i32,
        }
    }
}
