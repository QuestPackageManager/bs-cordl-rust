use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffers+MemoryManager_1")]
cordl_type! {
    #[il2cpp("System.Buffers", "MemoryManager`1", feature = "System+Buffers+MemoryManager_1")]
    class MemoryManager_1<T>: __il::Il2CppObject, contract = MemoryManager_1_Methods {
        methods {
            abstract(4) fn GetSpan() -> crate::System::Span_1<T>;
            abstract(5) fn Pin(elementIndex: i32) -> crate::System::Buffers::MemoryHandle;
            virtual(6) fn TryGetArray(segment: __il::ByRefMut<crate::System::ArraySegment_1<T>>) -> bool;
        }
    }
}
