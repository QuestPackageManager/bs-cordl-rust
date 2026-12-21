use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+GCHandlePool")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "GCHandlePool", feature = "UnityEngine+UIElements+UIR+GCHandlePool")]
    class GCHandlePool: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Handles: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Runtime::InteropServices::GCHandle>>,
            pub m_UsedHandlesCount: i32,
            pub k_AllocBatchSize: i32,
            pub _disposed_k__BackingField: bool,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn Get(target: __il::Gc<__il::Il2CppObject>) -> crate::System::Runtime::InteropServices::GCHandle;
            inst fn GetIntPtr(target: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr;
            ctor fn New(capacity: i32, allocBatchSize: i32);
            inst fn ReturnAll();
            inst fn _ctor(capacity: i32, allocBatchSize: i32) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
