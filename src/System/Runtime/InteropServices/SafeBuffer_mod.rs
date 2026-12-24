use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+SafeBuffer")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "SafeBuffer", feature = "System+Runtime+InteropServices+SafeBuffer")]
    class SafeBuffer: crate::Microsoft::Win32::SafeHandles::SafeHandleZeroOrMinusOneIsInvalid, contract = SafeBuffer_Methods {
        fields {
            pub _numBytes: crate::System::UIntPtr,
        }
        methods {
            inst fn AcquirePointer(pointer: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>);
            static fn NotInitialized() -> __il::Gc<crate::System::InvalidOperationException>;
            inst fn ReleasePointer();
        }
    }
}
