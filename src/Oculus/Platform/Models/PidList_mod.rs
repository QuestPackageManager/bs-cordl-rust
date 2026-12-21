use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+PidList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "PidList", feature = "Oculus+Platform+Models+PidList")]
    class PidList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::Pid>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
