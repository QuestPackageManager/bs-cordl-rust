use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRProfilerScope")]
cordl_type! {
    #[il2cpp("", "OVRProfilerScope", feature = "OVRProfilerScope")]
    struct OVRProfilerScope, default = zeroed {
        implements {
            crate::System::IDisposable,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
