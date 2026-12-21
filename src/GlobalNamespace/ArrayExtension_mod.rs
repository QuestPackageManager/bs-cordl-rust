use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ArrayExtension")]
cordl_type! {
    #[il2cpp("", "ArrayExtension", feature = "ArrayExtension")]
    class ArrayExtension: __il::Il2CppObject {
        methods {
            static fn IsValidIndex(array: __il::Gc<crate::System::Array>, index: i32) -> bool;
        }
    }
}
