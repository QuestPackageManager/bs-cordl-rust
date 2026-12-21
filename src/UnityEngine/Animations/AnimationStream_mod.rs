use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimationStream")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimationStream", feature = "UnityEngine+Animations+AnimationStream")]
    struct AnimationStream {
        fields {
            pub m_AnimatorBindingsVersion: u32,
            pub constant: crate::System::IntPtr,
            pub input: crate::System::IntPtr,
            pub output: crate::System::IntPtr,
            pub workspace: crate::System::IntPtr,
            pub inputStreamAccessor: crate::System::IntPtr,
            pub animationHandleBinder: crate::System::IntPtr,
        }
    }
}
