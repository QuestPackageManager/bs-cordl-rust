use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+NativeList_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "NativeList`1", feature = "UnityEngine+UIElements+UIR+NativeList_1")]
    class NativeList_1<T>: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_MemoryLabel: crate::Unity::Collections::MemoryLabel,
            pub m_NativeArray: crate::Unity::Collections::NativeArray_1<T>,
            pub m_Count: i32,
            pub _disposed_k__BackingField: bool,
        }
        methods {
            inst fn Add(src: crate::Unity::Collections::NativeSlice_1<T>);
            inst fn Clear();
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn Expand(newLength: i32);
            inst fn GetSlice(start: i32, length: i32) -> crate::Unity::Collections::NativeSlice_1<T>;
            ctor fn New(initialCapacity: i32, allocLabel: crate::Unity::Collections::MemoryLabel);
            inst fn _ctor(initialCapacity: i32, allocLabel: crate::Unity::Collections::MemoryLabel) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
