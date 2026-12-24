use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+IVoipPCMSource")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "IVoipPCMSource", feature = "Oculus+Platform+IVoipPCMSource")]
    interface IVoipPCMSource, contract = IVoipPCMSource_Methods {
        methods {
            virtual(0) fn GetPCM(dest: __il::Gc<__il::Il2CppArray<f32>>, length: i32) -> i32;
            virtual(3) fn PeekSizeElements() -> i32;
            virtual(1) fn SetSenderID(senderID: u64);
            virtual(2) fn Update();
        }
    }
}
