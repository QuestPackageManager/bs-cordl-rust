use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+ArrayPool")]
cordl_type! {
    #[il2cpp("ENet", "ArrayPool", feature = "ENet+ArrayPool")]
    class ArrayPool: __il::Il2CppObject {
        methods {
            static fn GetByteBuffer() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetPointerBuffer() -> __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>;
        }
    }
}
