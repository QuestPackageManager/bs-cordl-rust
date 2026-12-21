use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+StreamHelpers")]
cordl_type! {
    #[il2cpp("System.IO", "StreamHelpers", feature = "System+IO+StreamHelpers")]
    class StreamHelpers: __il::Il2CppObject {
        methods {
            static fn ValidateCopyToArgs(source: __il::Gc<crate::System::IO::Stream>, destination: __il::Gc<crate::System::IO::Stream>, bufferSize: i32);
        }
    }
}
