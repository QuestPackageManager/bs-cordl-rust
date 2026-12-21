use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+BinaryReadWriteHelper")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "BinaryReadWriteHelper", feature = "BeatSaber+AvatarCore+BinaryReadWriteHelper")]
    class BinaryReadWriteHelper: __il::Il2CppObject {
        methods {
            static fn ReadColor(binaryReader: __il::Gc<crate::System::IO::BinaryReader>) -> crate::UnityEngine::Color;
            static fn Write(binaryWriter: __il::Gc<crate::System::IO::BinaryWriter>, color: crate::UnityEngine::Color);
        }
    }
}
