use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRNativeBuffer")]
cordl_type! {
    #[il2cpp("", "OVRNativeBuffer", feature = "OVRNativeBuffer")]
    class OVRNativeBuffer: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub disposed: bool,
            pub m_numBytes: i32,
            pub m_ptr: crate::System::IntPtr,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            inst fn GetCapacity() -> i32;
            inst fn GetPointer(byteOffset: i32) -> crate::System::IntPtr;
            ctor fn New(numBytes: i32);
            inst fn Reallocate(numBytes: i32);
            inst fn Release();
            inst fn Reset(numBytes: i32);
            inst fn _ctor(numBytes: i32) = ".ctor";
        }
    }
}
