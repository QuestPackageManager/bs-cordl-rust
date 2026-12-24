use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+ReadOnlyNativeVector_1")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "ReadOnlyNativeVector`1", feature = "Unity+Hierarchy+ReadOnlyNativeVector_1")]
    struct ReadOnlyNativeVector_1<T> {
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_Count: i32,
        }
        methods {
            inst fn _ctor(ptr: crate::System::IntPtr, _cordl_size: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> T as __il::ByRefMut<T>;
        }
    }
}
