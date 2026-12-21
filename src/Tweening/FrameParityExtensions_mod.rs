use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tweening+FrameParityExtensions")]
cordl_type! {
    #[il2cpp("Tweening", "FrameParityExtensions", feature = "Tweening+FrameParityExtensions")]
    class FrameParityExtensions: __il::Il2CppObject {
        methods {
            static fn GetSwitchedParity(frameParity: crate::Tweening::FrameParity) -> crate::Tweening::FrameParity;
        }
    }
}
