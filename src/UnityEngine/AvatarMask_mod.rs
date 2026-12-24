use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AvatarMask")]
cordl_type! {
    #[il2cpp("UnityEngine", "AvatarMask", feature = "UnityEngine+AvatarMask")]
    class AvatarMask: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            inst fn GetHumanoidBodyPartActive(index: crate::UnityEngine::AvatarMaskBodyPart) -> bool;
            static fn GetHumanoidBodyPartActive_Injected(_unity_self: crate::System::IntPtr, index: crate::UnityEngine::AvatarMaskBodyPart) -> bool;
            inst fn GetTransformActive(index: i32) -> bool;
            inst fn GetTransformPath(index: i32) -> __il::Gc<__il::Il2CppString>;
            static fn GetTransformPath_Injected(_unity_self: crate::System::IntPtr, index: i32, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn GetTransformWeight(index: i32) -> f32;
            static fn GetTransformWeight_Injected(_unity_self: crate::System::IntPtr, index: i32) -> f32;
            static fn Internal_Create(_cordl_self: __il::Gc<crate::UnityEngine::AvatarMask>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_transformCount() -> i32;
            static fn get_transformCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
        }
    }
}
