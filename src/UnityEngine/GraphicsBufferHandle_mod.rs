use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GraphicsBufferHandle")]
cordl_type! {
    #[il2cpp("UnityEngine", "GraphicsBufferHandle", feature = "UnityEngine+GraphicsBufferHandle")]
    struct GraphicsBufferHandle {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::GraphicsBufferHandle>,
        }
        fields {
            pub value: u32,
        }
        methods {
            inst fn Equals_GraphicsBufferHandle1(other: crate::UnityEngine::GraphicsBufferHandle) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
