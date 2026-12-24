use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IDataArrays")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IDataArrays", feature = "UnityEngine+Rendering+IDataArrays")]
    interface IDataArrays, contract = IDataArrays_Methods {
        methods {
            virtual(1) fn Dispose();
            virtual(2) fn Grow(newCapacity: i32);
            virtual(0) fn Initialize(initCapacity: i32);
            virtual(3) fn Remove(index: i32, lastIndex: i32);
            virtual(4) fn SetDefault(index: i32);
        }
    }
}
