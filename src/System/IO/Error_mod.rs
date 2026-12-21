use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Error")]
cordl_type! {
    #[il2cpp("System.IO", "Error", feature = "System+IO+Error")]
    class Error: __il::Il2CppObject {
        methods {
            static fn GetEndOfFile() -> __il::Gc<crate::System::Exception>;
            static fn GetReadNotSupported() -> __il::Gc<crate::System::Exception>;
            static fn GetStreamIsClosed() -> __il::Gc<crate::System::Exception>;
            static fn GetWriteNotSupported() -> __il::Gc<crate::System::Exception>;
        }
    }
}
