use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+ReadCommand")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "ReadCommand", feature = "Unity+IO+LowLevel+Unsafe+ReadCommand")]
    struct ReadCommand {
        fields {
            pub Buffer: __il::Gc<__il::Il2CppObject>,
            pub Offset: i64,
            pub Size: i64,
        }
    }
}
