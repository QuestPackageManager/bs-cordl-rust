use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+VoipPCMSourceNative")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "VoipPCMSourceNative", feature = "Oculus+Platform+VoipPCMSourceNative")]
    class VoipPCMSourceNative: __il::Il2CppObject {
        implements {
            crate::Oculus::Platform::IVoipPCMSource,
        }
        fields {
            pub senderID: u64,
        }
        methods {
            inst fn GetPCM(dest: __il::Gc<__il::Il2CppArray<f32>>, length: i32) -> i32;
            ctor fn New();
            inst fn PeekSizeElements() -> i32;
            inst fn SetSenderID(senderID: u64);
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
