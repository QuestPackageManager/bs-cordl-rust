use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffers+IMemoryOwner_1")]
cordl_type! {
    #[il2cpp("System.Buffers", "IMemoryOwner`1", feature = "System+Buffers+IMemoryOwner_1")]
    interface IMemoryOwner_1<T> {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn get_Memory() -> crate::System::Memory_1<T>;
        }
    }
}
