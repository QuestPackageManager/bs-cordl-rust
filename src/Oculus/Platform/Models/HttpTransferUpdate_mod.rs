use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+HttpTransferUpdate")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "HttpTransferUpdate", feature = "Oculus+Platform+Models+HttpTransferUpdate")]
    class HttpTransferUpdate: __il::Il2CppObject {
        fields {
            pub _cordl_ID: u64,
            pub Payload: __il::Gc<__il::Il2CppArray<u8>>,
            pub IsCompleted: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
