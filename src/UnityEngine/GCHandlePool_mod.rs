use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GCHandlePool")]
cordl_type! {
    #[il2cpp("UnityEngine", "GCHandlePool", feature = "UnityEngine+GCHandlePool")]
    class GCHandlePool: __il::Il2CppObject {
        fields {
            pub m_handles: __il::Gc<__il::Il2CppArray<crate::System::Runtime::InteropServices::GCHandle>>,
            pub m_current: i32,
        }
        methods {
            inst fn Alloc(o: __il::Gc<__il::Il2CppObject>) -> crate::System::Runtime::InteropServices::GCHandle;
            inst fn AllocHandleIfNotNull(o: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr;
            inst fn Free(h: crate::System::Runtime::InteropServices::GCHandle);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
