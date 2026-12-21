use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CoreCameraValues")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CoreCameraValues", feature = "UnityEngine+Rendering+CoreCameraValues")]
    struct CoreCameraValues {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::CoreCameraValues>,
        }
        fields {
            pub filterMode: i32,
            pub cullingMask: u32,
            pub instanceID: i32,
        }
        methods {
            inst fn Equals_CoreCameraValues0(other: crate::UnityEngine::Rendering::CoreCameraValues) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
