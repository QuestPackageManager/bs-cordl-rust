use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+IUTF8Bytes")]
cordl_type! {
    #[il2cpp("Unity.Collections", "IUTF8Bytes", feature = "Unity+Collections+IUTF8Bytes")]
    interface IUTF8Bytes, contract = IUTF8Bytes_Methods {
        methods {
            virtual(1) fn GetUnsafePtr() -> __il::Gc<__il::Il2CppObject>;
            virtual(2) fn TryResize(newLength: i32, clearOptions: crate::Unity::Collections::NativeArrayOptions) -> bool;
            virtual(0) fn get_IsEmpty() -> bool;
        }
    }
}
